use std::sync::Arc;

use crate::application::commands::unwatch_all_worktrees_command::UnwatchAllWorktreesCommand;
use crate::application::ports::worktree_watcher::WorktreeWatcher;
use crate::application::services::worktree_watching::WorktreeWatching;

/// Stops watching the worktree registry of every project, for good (the app is exiting: a
/// later `SyncWorktreeWatches` watches nothing); returns how many were watched. Waits for a
/// `SyncWorktreeWatches` under way, so none is left watching after.
#[derive(Clone)]
pub struct UnwatchAllWorktreesHandler {
    watcher: Arc<dyn WorktreeWatcher>,
    watching: WorktreeWatching,
}

impl UnwatchAllWorktreesHandler {
    pub(crate) fn new(watcher: Arc<dyn WorktreeWatcher>, watching: WorktreeWatching) -> Self {
        Self { watcher, watching }
    }

    pub fn handle(&self, _command: UnwatchAllWorktreesCommand) -> usize {
        self.watching.stop(|| {
            let watched = self.watcher.watched();
            for project_id in &watched {
                self.watcher.unwatch(*project_id);
            }
            watched.len()
        })
    }
}
