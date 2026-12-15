use shared::Timestamp;

use crate::domain::types::agent_parent::AgentParent;

/// An `Agent` tool call whose subagent has not started yet: what the parent asked for, kept to
/// give the subagent its description when it starts (`SubagentStart` does not carry it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLaunch {
    pub tool_use_id: Option<String>,
    pub description: Option<String>,
    pub agent_type: Option<String>,
    pub parent: AgentParent,
    pub requested_at: Timestamp,
}
