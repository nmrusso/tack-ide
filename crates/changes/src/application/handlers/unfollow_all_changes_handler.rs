use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::unfollow_all_changes_command::UnfollowAllChangesCommand;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::domain::model::followed_worktrees::FollowedWorktrees;

/// Stops following every worktree's changes; returns how many were followed.
#[derive(Clone)]
pub struct UnfollowAllChangesHandler {
    watcher: Arc<dyn GitStateWatcher>,
    followed: Arc<Mutex<FollowedWorktrees>>,
}

impl UnfollowAllChangesHandler {
    pub(crate) fn new(
        watcher: Arc<dyn GitStateWatcher>,
        followed: Arc<Mutex<FollowedWorktrees>>,
    ) -> Self {
        Self { watcher, followed }
    }

    pub fn handle(&self, _command: UnfollowAllChangesCommand) -> usize {
        let roots = self.followed.lock_unpoisoned().release_all();
        for root in &roots {
            self.watcher.unwatch(root);
        }
        if !roots.is_empty() {
            tracing::info!(
                worktrees = roots.len(),
                "stopped following every worktree's changes"
            );
        }
        roots.len()
    }
}
