use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::application::commands::note_working_tree_change_command::NoteWorkingTreeChangeCommand;
use crate::application::ports::git_state_watcher::GitStateWatcher;
use crate::domain::model::followed_worktrees::FollowedWorktrees;

/// Hands working-tree file changes to the watch of each followed worktree they are in (the
/// deepest one), once per worktree; changes in no followed worktree are dropped.
#[derive(Clone)]
pub struct NoteWorkingTreeChangeHandler {
    watcher: Arc<dyn GitStateWatcher>,
    followed: Arc<Mutex<FollowedWorktrees>>,
}

impl NoteWorkingTreeChangeHandler {
    pub(crate) fn new(
        watcher: Arc<dyn GitStateWatcher>,
        followed: Arc<Mutex<FollowedWorktrees>>,
    ) -> Self {
        Self { watcher, followed }
    }

    pub fn handle(&self, command: NoteWorkingTreeChangeCommand) {
        let followed = self.followed.lock_unpoisoned();
        let changed: Vec<&Path> = if command.paths.is_empty() {
            vec![command.root.as_path()]
        } else {
            command.paths.iter().map(PathBuf::as_path).collect()
        };
        let mut worktrees: Vec<&Path> = Vec::new();
        for path in changed {
            if let Some(worktree) = followed.containing(path)
                && !worktrees.contains(&worktree)
            {
                worktrees.push(worktree);
            }
        }
        for worktree in worktrees {
            self.watcher.working_tree_changed(worktree);
        }
    }
}
