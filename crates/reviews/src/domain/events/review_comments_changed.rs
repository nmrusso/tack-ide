use std::path::PathBuf;

use sessions::SessionId;

/// The review comments of a context (a session's comments on a worktree) changed: added,
/// edited, deleted, sent or re-anchored. Whoever shows them should read them again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewCommentsChanged {
    pub session_id: SessionId,
    /// The root of the worktree they comment.
    pub worktree: PathBuf,
}
