use shared::SessionId;
use std::path::PathBuf;

use crate::application::ports::session_worktrees::SessionWorktrees;

/// `SessionWorktrees` that knows none: subagents get no active worktree (test default; feature
/// `test-support`, never in the app).
pub(crate) struct NoSessionWorktrees;

impl SessionWorktrees for NoSessionWorktrees {
    fn worktree_containing(&self, _session_id: SessionId, _paths: &[PathBuf]) -> Option<PathBuf> {
        None
    }
}
