use shared::SessionId;

/// Find and bind the id its CLI gave a session launched in this run (Codex, from its rollout
/// file). Not exposed to the UI: dispatched when a session starts running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindProviderSessionCommand {
    pub session_id: SessionId,
}
