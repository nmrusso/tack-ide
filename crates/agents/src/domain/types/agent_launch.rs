/// The `Agent` call that launched a subagent, as Claude records it next to the subagent's
/// transcript (`agent-<id>.meta.json`: `toolUseId`, `description`, `agentType`). Exact, unlike
/// matching a `SubagentStart` with the pending launches by type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLaunch {
    pub tool_use_id: String,
    pub description: Option<String>,
    pub agent_type: Option<String>,
}
