use projects::ProjectId;
use sessions::{InputDelivery, SessionId};

use crate::domain::types::review_error::ReviewError;

/// Port: the sessions reviews are about and are sent to (the Session module, through its
/// contract).
pub trait ReviewSessions: Send + Sync {
    /// The project session `session_id` belongs to; `None` for a session the app does not know.
    fn project_of(&self, session_id: SessionId) -> Option<ProjectId>;

    /// Writes `message` to the session's CLI and submits it. Blocking.
    ///
    /// # Errors
    ///
    /// `SessionNotFound`, `SessionUnavailable` (its CLI cannot take it now, with the reason) or
    /// `SendFailed`.
    fn send(&self, session_id: SessionId, message: &str) -> Result<InputDelivery, ReviewError>;
}
