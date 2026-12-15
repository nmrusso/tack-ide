use projects::ProjectId;
use sessions::wiring::SessionHandlers;
use sessions::{
    FindSessionProjectQuery, InputDelivery, SendToSessionCommand, SessionError, SessionId,
};

use crate::application::ports::review_sessions::ReviewSessions;
use crate::domain::types::review_error::ReviewError;

/// `ReviewSessions` on the Session module's contract: `FindSessionProject` and `SendToSession`
/// (a bracketed paste, then Enter).
pub(crate) struct ModuleReviewSessions {
    sessions: SessionHandlers,
}

impl ModuleReviewSessions {
    pub(crate) fn new(sessions: SessionHandlers) -> Self {
        Self { sessions }
    }
}

impl ReviewSessions for ModuleReviewSessions {
    fn project_of(&self, session_id: SessionId) -> Option<ProjectId> {
        self.sessions
            .find_session_project
            .handle(FindSessionProjectQuery { session_id })
    }

    fn send(&self, session_id: SessionId, message: &str) -> Result<InputDelivery, ReviewError> {
        self.sessions
            .send_to_session
            .handle(SendToSessionCommand {
                session_id,
                text: message.to_owned(),
                submit: true,
            })
            .map_err(|error| match error {
                SessionError::SessionNotFound(id) => ReviewError::SessionNotFound(id.to_string()),
                SessionError::SessionClosed(_) | SessionError::InputRefused { .. } => {
                    ReviewError::SessionUnavailable(error.to_string())
                }
                other => ReviewError::SendFailed(other.to_string()),
            })
    }
}
