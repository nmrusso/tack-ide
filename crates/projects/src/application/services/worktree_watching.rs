use std::sync::{Arc, Mutex};

use shared::MutexExt;

/// One change of the worktree watches at a time (a sync, or stopping them all), and whether
/// they were stopped for good: once the app stopped watching (it is exiting), a sync a late
/// `ProjectOpened` or `ProjectClosed` brings watches nothing.
#[derive(Clone, Default)]
pub(crate) struct WorktreeWatching {
    stopped: Arc<Mutex<bool>>,
}

impl WorktreeWatching {
    /// Runs `sync` alone, unless the watches were stopped; `false` when it did not run.
    pub(crate) fn sync_unless_stopped(&self, sync: impl FnOnce()) -> bool {
        let stopped = self.stopped.lock_unpoisoned();
        if *stopped {
            return false;
        }
        sync();
        true
    }

    /// Runs `stop` alone (after a sync under way) and stops the watches for good.
    pub(crate) fn stop<T>(&self, stop: impl FnOnce() -> T) -> T {
        let mut stopped = self.stopped.lock_unpoisoned();
        *stopped = true;
        stop()
    }
}
