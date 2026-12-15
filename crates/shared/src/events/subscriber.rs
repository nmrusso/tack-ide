use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::errors::shared_error::SharedError;
use crate::events::event_burst::EventBurst;
use crate::events::event_subscription::EventSubscription;
use crate::sync::mutex_ext::MutexExt;

/// A running subscriber (`EventSubscription::spawn_subscriber`): an async task that receives the
/// events and runs the callbacks on Tokio's blocking pool, one at a time and in order, so they
/// may block (the disk, git, the database) without stalling the async workers or another
/// subscriber. It ends when the bus closes. Dropping this handle does not stop it.
#[derive(Debug)]
pub struct Subscriber {
    task: JoinHandle<()>,
}

impl Subscriber {
    /// Starts the event-by-event loop on the current Tokio runtime.
    pub(crate) fn spawn<E, F, L>(
        mut subscription: EventSubscription<E>,
        name: &str,
        on_event: F,
        on_lag: L,
    ) -> Result<Self, SharedError>
    where
        E: Clone + Send + 'static,
        F: FnMut(E) + Send + 'static,
        L: FnMut(u64) + Send + 'static,
    {
        let runtime = Handle::try_current().map_err(|_| SharedError::NoAsyncRuntime)?;
        let name = name.to_owned();
        let on_event = Arc::new(Mutex::new(on_event));
        let on_lag = Arc::new(Mutex::new(on_lag));
        let task = runtime.spawn(async move {
            loop {
                match subscription.recv().await {
                    Ok(event) => on_blocking_pool(&name, &on_event, event).await,
                    Err(SharedError::EventBusLagged { skipped }) => {
                        on_blocking_pool(&name, &on_lag, skipped).await;
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Self { task })
    }

    /// Starts the burst-by-burst loop (`recv_burst`) on the current Tokio runtime.
    pub(crate) fn spawn_bursts<E, F>(
        mut subscription: EventSubscription<E>,
        name: &str,
        max_wait: Duration,
        on_burst: F,
    ) -> Result<Self, SharedError>
    where
        E: Clone + Send + 'static,
        F: FnMut(EventBurst<E>) + Send + 'static,
    {
        let runtime = Handle::try_current().map_err(|_| SharedError::NoAsyncRuntime)?;
        let name = name.to_owned();
        let on_burst = Arc::new(Mutex::new(on_burst));
        let task = runtime.spawn(async move {
            while let Ok(burst) = subscription.recv_burst(max_wait).await {
                on_blocking_pool(&name, &on_burst, burst).await;
            }
        });
        Ok(Self { task })
    }

    /// Whether the subscriber has ended (its bus closed).
    pub fn is_finished(&self) -> bool {
        self.task.is_finished()
    }

    /// Waits until the subscriber ends (its bus closed).
    pub async fn join(self) {
        self.task.await.ok();
    }
}

/// The default lag policy: log who lost how many events.
pub(crate) fn warn_lagged(name: &str) -> impl FnMut(u64) + Send + 'static {
    let name = name.to_owned();
    move |skipped| {
        tracing::warn!(subscriber = %name, skipped, "events lost: the subscriber fell behind");
    }
}

/// Runs `callback(argument)` on the blocking pool and waits for it. A callback that panics is
/// logged and the subscriber goes on with the next event (the mutex is not left poisoned for
/// it: `lock_unpoisoned`).
async fn on_blocking_pool<A, C>(name: &str, callback: &Arc<Mutex<C>>, argument: A)
where
    A: Send + 'static,
    C: FnMut(A) + Send + 'static,
{
    let callback = Arc::clone(callback);
    let ran = tokio::task::spawn_blocking(move || {
        let mut callback = callback.lock_unpoisoned();
        (*callback)(argument);
    })
    .await;
    if let Err(error) = ran {
        tracing::error!(subscriber = %name, %error, "event handler failed");
    }
}
