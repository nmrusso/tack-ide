use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use crate::domain::types::detected_run::DetectedRun;

type Scan = Arc<OnceLock<Vec<DetectedRun>>>;

/// The scans of worktrees going on, one for each worktree: asking for one meanwhile waits for it
/// and gets what it finds. Nothing is kept afterwards.
#[derive(Clone, Default)]
pub(crate) struct RunningScans {
    scans: Arc<Mutex<HashMap<PathBuf, Scan>>>,
}

impl RunningScans {
    /// What the running scan of `worktree` finds, or `scan` when there is none.
    pub(crate) fn join(
        &self,
        worktree: &Path,
        scan: impl FnOnce() -> Vec<DetectedRun>,
    ) -> Vec<DetectedRun> {
        let running = self
            .lock()
            .entry(worktree.to_path_buf())
            .or_default()
            .clone();
        let found = running.get_or_init(scan).clone();
        let mut scans = self.lock();
        // The first one back forgets it; by then another scan may have started.
        if scans
            .get(worktree)
            .is_some_and(|current| Arc::ptr_eq(current, &running))
        {
            scans.remove(worktree);
        }
        found
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<PathBuf, Scan>> {
        self.scans.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
