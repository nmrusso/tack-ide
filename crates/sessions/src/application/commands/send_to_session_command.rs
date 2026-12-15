use shared::SessionId;

/// Write `text` to session `session_id`'s CLI as one bracketed paste, then submit it (Enter)
/// when `submit`. Not exposed to the UI: other modules send through it (the Reviews module
/// sends a review to the session that made the changes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendToSessionCommand {
    pub session_id: SessionId,
    pub text: String,
    pub submit: bool,
}
