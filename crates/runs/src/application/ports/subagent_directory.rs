use std::path::PathBuf;

use agents::AgentId;
use sessions::SessionId;

use crate::domain::types::annotation_target::AnnotationTarget;

/// Port: what the app knows about a session's subagents (the Agents module, through its
/// contract).
pub trait SubagentDirectory: Send + Sync {
    /// Subagent `agent_id` of `session_id`, working in `worktree`, as whom annotations are
    /// about: its type and description while the app knows it, else only its id.
    fn target(
        &self,
        session_id: SessionId,
        agent_id: &AgentId,
        worktree: Option<PathBuf>,
    ) -> AnnotationTarget;
}
