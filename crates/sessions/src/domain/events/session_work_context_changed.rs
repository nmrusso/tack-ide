use std::path::PathBuf;

use shared::SessionId;

/// A session's main agent moved into another worktree of its project than before (TECHNICAL.md
/// §3.5 Project, "The session owns the worktree"), or into a linked one that is now the
/// worktree it works in: `worktree` is the folder of its active worktree now, `work_worktree`
/// the worktree it works in (TECHNICAL.md §3.5 Session, "Location"), kept when it moves back to
/// the main one. A subagent's work never changes either.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionWorkContextChanged {
    pub session_id: SessionId,
    pub worktree: PathBuf,
    pub work_worktree: Option<PathBuf>,
}
