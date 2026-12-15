use shared::SessionId;

/// The provider session `session_id` runs while it is open. Not exposed to the UI: other modules ask it (the
/// Inbox module, when a session waits for the user).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FindSessionProviderQuery {
    pub session_id: SessionId,
}
