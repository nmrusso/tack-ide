use sessions::SessionId;

use crate::domain::types::message_delivery::MessageDelivery;
use crate::domain::types::run_error::RunError;

/// Port: the prompt of a session's CLI (the Session module, through its contract).
pub trait SessionPrompt: Send + Sync {
    /// Types `text` into the session's prompt as one bracketed paste, **without** submitting it
    /// (the user reviews it and presses Enter). Blocking.
    ///
    /// # Errors
    ///
    /// `SessionNotFound`, `SessionUnavailable` (its CLI cannot take it now, with the reason) or
    /// `SendFailed`.
    fn type_into(&self, session_id: SessionId, text: &str) -> Result<MessageDelivery, RunError>;
}
