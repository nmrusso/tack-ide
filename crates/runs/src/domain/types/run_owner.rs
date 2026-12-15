use agents::AgentId;
use sessions::SessionId;

/// Whose work a run runs: a session, or one of its subagents (in the subagent's worktree).
/// The run's terminal belongs to the session either way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOwner {
    pub session_id: SessionId,
    pub subagent_id: Option<AgentId>,
}
