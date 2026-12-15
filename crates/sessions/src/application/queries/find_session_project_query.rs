use shared::SessionId;

/// The project session `session_id` belongs to. Not exposed to the UI: other modules ask it
/// (the Agents module, for every subagent tool call it attributes to a worktree).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FindSessionProjectQuery {
    pub session_id: SessionId,
}
