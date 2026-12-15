use shared::SessionId;

/// The subagents of session `session_id`, in the order they started. Other modules read them
/// through it (a subagent's description, its worktree); the UI sends its own form,
/// `ListSessionAgents`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindSessionAgentsQuery {
    pub session_id: SessionId,
}
