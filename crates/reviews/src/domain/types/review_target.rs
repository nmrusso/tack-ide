use agents::AgentId;

/// Who a review is about, and so how its message is addressed. The message always goes to the
/// session: a subagent cannot be written to from outside, its parent session passes it on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewTarget {
    /// The session's own work.
    Session,
    /// The work of a subagent of the session; its type and description when still known (the
    /// app does not keep subagents across restarts).
    Subagent {
        agent_id: AgentId,
        agent_type: Option<String>,
        description: Option<String>,
    },
}
