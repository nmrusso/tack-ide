use std::io;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use shared::MutexExt;

use crate::application::commands::sample_resource_usage_command::SampleResourceUsageCommand;
use crate::application::handlers::sample_resource_usage_handler::SampleResourceUsageHandler;
use crate::application::services::usage_watch::UsageWatch;

/// On its own thread: `SampleResourceUsage` whenever a sample is due, sleeping in between —
/// until the next one is due or the watchers change (a watch samples at once). Nobody
/// watching: it sleeps until someone does. Runs until stopped (or dropped).
///
/// Not a `shared::PeriodicJob`: its next delay is the one the tick answers (the watchers'
/// interval, or none), and it wakes up early when the watchers change. Both come from
/// `UsageWatch`, whose condition variable is also its stop signal (`close`), so the job keeps its
/// own loop; its stop is as deterministic as `PeriodicJob::stop`.
pub(crate) struct ResourceSamplingJob {
    watch: Arc<UsageWatch>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl ResourceSamplingJob {
    pub(crate) fn start(
        handler: SampleResourceUsageHandler,
        watch: Arc<UsageWatch>,
    ) -> io::Result<Self> {
        let watched = watch.clone();
        let thread = thread::Builder::new()
            .name("resource-sampling".to_owned())
            .spawn(move || {
                loop {
                    let seen = watched.generation();
                    let next = handler.handle(SampleResourceUsageCommand {});
                    if !watched.wait(seen, next) {
                        break;
                    }
                }
            })?;
        Ok(Self {
            watch,
            thread: Mutex::new(Some(thread)),
        })
    }

    /// Ends the job and waits for its thread: no sample starts after it, and one under way (a
    /// read of `/proc`, milliseconds) finishes first, so nothing it uses is torn down under it.
    /// Idempotent.
    pub(crate) fn stop(&self) {
        self.watch.close();
        let Some(thread) = self.thread.lock_unpoisoned().take() else {
            return;
        };
        if thread.join().is_err() {
            tracing::error!("the resource sampling job ended by a panic");
        }
    }
}

impl Drop for ResourceSamplingJob {
    fn drop(&mut self) {
        self.stop();
    }
}
