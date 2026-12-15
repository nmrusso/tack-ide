use agents::AgentId;
use sessions::SessionId;

use crate::domain::types::review_target::ReviewTarget;

/// Port: what the app knows about a session's subagents (the Agents module, through its
/// contract).
pub trait SubagentDirectory: Send + Sync {
    /// Subagent `agent_id` of session `session_id` as a review target: its type and
    /// description when the app still knows it, else only its id.
    fn target(&self, session_id: SessionId, agent_id: &AgentId) -> ReviewTarget;
}
