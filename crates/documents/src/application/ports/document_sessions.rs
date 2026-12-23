use std::path::PathBuf;

use projects::ProjectId;
use sessions::SessionId;

use crate::domain::types::document_session::DocumentSession;

/// Port: the sessions documents belong to, and where their agents work.
pub trait DocumentSessions: Send + Sync {
    /// An open session (running or not); `None` for one that is closed or unknown.
    fn find(&self, session_id: SessionId) -> Option<DocumentSession>;

    /// The worktree the subagent `agent_id` works in; `None` when it is not known, or it works
    /// where its session does.
    fn subagent_folder(&self, session_id: SessionId, agent_id: &str) -> Option<PathBuf>;

    /// The session is open, or a saved set of its project can bring it back. When that cannot be
    /// told, it is.
    fn is_kept(&self, session_id: SessionId, project_id: ProjectId) -> bool;
}
