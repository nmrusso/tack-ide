use crate::domain::model::agent_id::AgentId;

/// Who launched a subagent: the session's main agent, or another subagent (nested launch, when
/// the `Agent` tool is called from inside a subagent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentParent {
    Session,
    Agent(AgentId),
}
