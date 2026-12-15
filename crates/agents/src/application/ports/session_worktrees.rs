use shared::SessionId;
use std::path::PathBuf;

/// Port: the worktrees of the project a session belongs to (the adapter asks the Session and
/// Project modules).
pub trait SessionWorktrees: Send + Sync {
    /// The worktree of `session_id`'s project (as last listed, its main one included)
    /// containing the most recent of `paths` that is in one; `None` when none is, or the
    /// session or its project is unknown or not a git repository.
    fn worktree_containing(&self, session_id: SessionId, paths: &[PathBuf]) -> Option<PathBuf>;
}
