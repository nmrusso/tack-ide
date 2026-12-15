use std::time::Duration;

use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::time::Instant;

use crate::errors::shared_error::SharedError;
use crate::events::event_burst::EventBurst;
use crate::events::subscriber::{Subscriber, warn_lagged};

/// The receiving end of an `EventBus` subscription.
#[derive(Debug)]
pub struct EventSubscription<E> {
    receiver: Receiver<E>,
}

impl<E: Clone> EventSubscription<E> {
    pub(crate) fn new(receiver: Receiver<E>) -> Self {
        Self { receiver }
    }

    /// Waits for the next event.
    ///
    /// # Errors
    ///
    /// `EventBusLagged` when the subscriber fell behind and older events were dropped (the next
    /// call continues with the oldest event still buffered); `EventBusClosed` when no event will
    /// ever arrive again.
    pub async fn recv(&mut self) -> Result<E, SharedError> {
        self.receiver.recv().await.map_err(|error| match error {
            RecvError::Closed => SharedError::EventBusClosed,
            RecvError::Lagged(skipped) => SharedError::EventBusLagged { skipped },
        })
    }

    /// Waits for the next event, blocking the thread: for a subscriber running on a thread of its
    /// own (it panics when called from async code).
    ///
    /// # Errors
    ///
    /// As `recv`.
    pub fn blocking_recv(&mut self) -> Result<E, SharedError> {
        self.receiver.blocking_recv().map_err(|error| match error {
            RecvError::Closed => SharedError::EventBusClosed,
            RecvError::Lagged(skipped) => SharedError::EventBusLagged { skipped },
        })
    }

    /// The next event if one is already waiting, `None` otherwise.
    ///
    /// # Errors
    ///
    /// As `recv`.
    pub fn try_recv(&mut self) -> Result<Option<E>, SharedError> {
        match self.receiver.try_recv() {
            Ok(event) => Ok(Some(event)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Closed) => Err(SharedError::EventBusClosed),
            Err(TryRecvError::Lagged(skipped)) => Err(SharedError::EventBusLagged { skipped }),
        }
    }

    /// Waits for the next event, then gathers every event published within `max_wait` of it
    /// (with `Duration::ZERO`: the ones already waiting), so a burst is handled once. Events
    /// lost to lag meanwhile are counted in the burst, not returned as an error.
    ///
    /// # Errors
    ///
    /// `EventBusClosed` only when nothing arrived before the bus closed; a burst cut short by the
    /// close is returned and the next call reports the close.
    pub async fn recv_burst(&mut self, max_wait: Duration) -> Result<EventBurst<E>, SharedError> {
        let mut burst = EventBurst::new();
        loop {
            match self.recv().await {
                Ok(event) => {
                    burst.push(event);
                    break;
                }
                Err(SharedError::EventBusLagged { skipped }) => burst.skip(skipped),
                Err(error) if burst.is_empty() => return Err(error),
                Err(_) => return Ok(burst),
            }
        }
        // A `max_wait` too large for the clock: only what is already waiting.
        let deadline = Instant::now().checked_add(max_wait);
        loop {
            let next = match self.try_recv() {
                Ok(Some(event)) => Ok(event),
                Ok(None) => {
                    let Some(deadline) = deadline else { break };
                    match tokio::time::timeout_at(deadline, self.recv()).await {
                        Ok(next) => next,
                        Err(_elapsed) => break,
                    }
                }
                Err(error) => Err(error),
            };
            match next {
                Ok(event) => burst.push(event),
                Err(SharedError::EventBusLagged { skipped }) => burst.skip(skipped),
                Err(_) => break,
            }
        }
        Ok(burst)
    }
}

impl<E: Clone + Send + 'static> EventSubscription<E> {
    /// Hands this subscription to a subscriber named `name` (in logs) that runs `on_event` for
    /// each event, in order, on Tokio's blocking pool (so it may block), until the bus closes.
    /// Events lost because it fell behind are logged as a warning with its name.
    ///
    /// # Errors
    ///
    /// `NoAsyncRuntime` when called outside a Tokio runtime (enter the app's runtime first).
    pub fn spawn_subscriber<F>(self, name: &str, on_event: F) -> Result<Subscriber, SharedError>
    where
        F: FnMut(E) + Send + 'static,
    {
        Subscriber::spawn(self, name, on_event, warn_lagged(name))
    }

    /// `spawn_subscriber`, with `on_lag(skipped)` instead of the warning when events are lost
    /// (also on the blocking pool, in order with the events).
    ///
    /// # Errors
    ///
    /// As `spawn_subscriber`.
    pub fn spawn_subscriber_with_lag<F, L>(
        self,
        name: &str,
        on_event: F,
        on_lag: L,
    ) -> Result<Subscriber, SharedError>
    where
        F: FnMut(E) + Send + 'static,
        L: FnMut(u64) + Send + 'static,
    {
        Subscriber::spawn(self, name, on_event, on_lag)
    }

    /// `spawn_subscriber` for a subscriber that handles a burst once: `on_burst` gets each
    /// `recv_burst(max_wait)`, lost events counted in it.
    ///
    /// # Errors
    ///
    /// As `spawn_subscriber`.
    pub fn spawn_burst_subscriber<F>(
        self,
        name: &str,
        max_wait: Duration,
        on_burst: F,
    ) -> Result<Subscriber, SharedError>
    where
        F: FnMut(EventBurst<E>) + Send + 'static,
    {
        Subscriber::spawn_bursts(self, name, max_wait, on_burst)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use tokio::sync::mpsc;

    use crate::errors::shared_error::SharedError;
    use crate::events::broadcast_event_bus::BroadcastEventBus;
    use crate::events::event_bus::EventBus;

    const PATIENCE: Duration = Duration::from_secs(5);

    type Log = Arc<Mutex<Vec<String>>>;

    /// A log and a handle to write it from a subscriber.
    fn log() -> (Log, Log) {
        let log = Arc::new(Mutex::new(Vec::new()));
        (log.clone(), log)
    }

    fn entries(log: &Mutex<Vec<String>>) -> Vec<String> {
        log.lock().unwrap().clone()
    }

    #[tokio::test]
    async fn a_subscriber_receives_the_events_in_order_until_the_bus_closes() {
        let bus = BroadcastEventBus::new(8);
        let (log, written) = log();
        let subscriber = bus
            .subscribe()
            .spawn_subscriber("test-order", move |event: u32| {
                written.lock().unwrap().push(format!("event {event}"));
            })
            .unwrap();

        for event in 1..=5 {
            bus.publish(event);
        }
        drop(bus);
        tokio::time::timeout(PATIENCE, subscriber.join())
            .await
            .expect("the subscriber ended with the bus");

        assert_eq!(
            entries(&log),
            ["event 1", "event 2", "event 3", "event 4", "event 5"]
        );
    }

    #[tokio::test]
    async fn a_lagging_subscriber_is_told_how_many_events_it_missed() {
        let bus = BroadcastEventBus::new(2);
        let (log, written) = log();
        let lags = written.clone();
        let subscriber = bus
            .subscribe()
            .spawn_subscriber_with_lag(
                "test-lag",
                move |event: u32| written.lock().unwrap().push(format!("event {event}")),
                move |skipped| lags.lock().unwrap().push(format!("lag {skipped}")),
            )
            .unwrap();

        // The current-thread runtime runs the subscriber only once this test awaits.
        for event in 1..=4 {
            bus.publish(event);
        }
        drop(bus);
        tokio::time::timeout(PATIENCE, subscriber.join())
            .await
            .unwrap();

        assert_eq!(entries(&log), ["lag 2", "event 3", "event 4"]);
    }

    #[tokio::test]
    async fn the_default_lag_policy_keeps_the_subscriber_going() {
        let bus = BroadcastEventBus::new(2);
        let (log, written) = log();
        let subscriber = bus
            .subscribe()
            .spawn_subscriber("test-default-lag", move |event: u32| {
                written.lock().unwrap().push(format!("event {event}"));
            })
            .unwrap();

        for event in 1..=4 {
            bus.publish(event);
        }
        drop(bus);
        tokio::time::timeout(PATIENCE, subscriber.join())
            .await
            .unwrap();

        assert_eq!(entries(&log), ["event 3", "event 4"]);
    }

    #[tokio::test]
    async fn on_event_runs_off_the_async_workers_so_it_may_block() {
        let bus = BroadcastEventBus::new(8);
        let worker = thread::current().id();
        let (answer, waits_for_answer) = std::sync::mpsc::channel::<()>();
        let (handled, mut handled_on) = mpsc::unbounded_channel();
        let _subscriber = bus
            .subscribe()
            .spawn_subscriber("test-blocking", move |_: u32| {
                // Blocks until the test (on the only async worker) answers: run on that
                // worker, it would time out instead.
                let answered = waits_for_answer.recv_timeout(PATIENCE).is_ok();
                handled.send((thread::current().id(), answered)).ok();
            })
            .unwrap();

        bus.publish(1);
        tokio::time::sleep(Duration::from_millis(20)).await;
        answer.send(()).unwrap();
        let (thread, answered) = tokio::time::timeout(PATIENCE, handled_on.recv())
            .await
            .unwrap()
            .unwrap();

        assert!(answered, "the async worker was blocked by the handler");
        assert_ne!(thread, worker);
    }

    #[tokio::test]
    async fn a_handler_that_panics_does_not_end_the_subscriber() {
        let bus = BroadcastEventBus::new(8);
        let (log, written) = log();
        let subscriber = bus
            .subscribe()
            .spawn_subscriber("test-panic", move |event: u32| {
                assert_ne!(event, 1, "handler failure under test");
                written.lock().unwrap().push(format!("event {event}"));
            })
            .unwrap();

        bus.publish(1);
        bus.publish(2);
        drop(bus);
        tokio::time::timeout(PATIENCE, subscriber.join())
            .await
            .unwrap();

        assert_eq!(entries(&log), ["event 2"]);
    }

    #[test]
    fn spawning_a_subscriber_outside_an_async_runtime_is_refused() {
        let bus = BroadcastEventBus::<u32>::new(8);
        let spawned = bus.subscribe().spawn_subscriber("test-no-runtime", |_| {});
        assert!(matches!(spawned, Err(SharedError::NoAsyncRuntime)));
    }

    #[tokio::test]
    async fn a_burst_holds_every_event_already_waiting() {
        let bus = BroadcastEventBus::new(8);
        let mut subscription = bus.subscribe();
        for event in [1, 2, 3] {
            bus.publish(event);
        }

        let burst = subscription.recv_burst(Duration::ZERO).await.unwrap();

        assert_eq!(burst.events(), [1, 2, 3]);
        assert!(!burst.lagged());
    }

    #[tokio::test]
    async fn a_burst_holds_the_events_arriving_within_max_wait_of_the_first() {
        let bus = Arc::new(BroadcastEventBus::new(8));
        let mut subscription = bus.subscribe();
        let publisher = bus.clone();
        tokio::spawn(async move {
            publisher.publish(1);
            tokio::time::sleep(Duration::from_millis(10)).await;
            publisher.publish(2);
        });

        let burst = subscription
            .recv_burst(Duration::from_millis(500))
            .await
            .unwrap();
        bus.publish(3);
        let next = subscription.recv_burst(Duration::ZERO).await.unwrap();

        assert_eq!(burst.events(), [1, 2]);
        assert_eq!(next.events(), [3]);
    }

    #[tokio::test]
    async fn a_burst_counts_the_events_lost_to_lag() {
        let bus = BroadcastEventBus::new(2);
        let mut subscription = bus.subscribe();
        for event in 1..=4 {
            bus.publish(event);
        }

        let burst = subscription.recv_burst(Duration::ZERO).await.unwrap();

        assert_eq!(burst.events(), [3, 4]);
        assert_eq!(burst.skipped(), 2);
        assert!(burst.lagged());
    }

    #[tokio::test]
    async fn a_burst_cut_by_the_closing_bus_is_returned_then_the_bus_is_closed() {
        let bus = BroadcastEventBus::new(8);
        let mut subscription = bus.subscribe();
        bus.publish(1);
        drop(bus);

        let burst = subscription
            .recv_burst(Duration::from_millis(500))
            .await
            .unwrap();
        assert_eq!(burst.events(), [1]);
        assert_eq!(
            subscription.recv_burst(Duration::ZERO).await.unwrap_err(),
            SharedError::EventBusClosed
        );
    }

    #[tokio::test]
    async fn a_burst_subscriber_handles_each_burst_once() {
        let bus = BroadcastEventBus::new(8);
        let (bursts, mut handled) = mpsc::unbounded_channel();
        let subscriber = bus
            .subscribe()
            .spawn_burst_subscriber("test-bursts", Duration::ZERO, move |burst| {
                bursts.send(burst.into_events()).ok();
            })
            .unwrap();

        for event in [1_u32, 2, 3] {
            bus.publish(event);
        }
        drop(bus);
        tokio::time::timeout(PATIENCE, subscriber.join())
            .await
            .unwrap();

        assert_eq!(handled.recv().await.unwrap(), [1, 2, 3]);
        assert!(handled.recv().await.is_none());
    }
}
