use sessions::wiring::SessionHandlers;
use sessions::{InputDelivery, SendToSessionCommand, SessionError, SessionId};
use shared::FailureCause;

use crate::application::ports::session_prompt::SessionPrompt;
use crate::domain::types::message_delivery::MessageDelivery;
use crate::domain::types::run_error::RunError;

/// `SessionPrompt` on the Session module's contract: `SendToSession` without submitting (one
/// bracketed paste, control characters dropped).
pub(crate) struct ModuleSessionPrompt {
    sessions: SessionHandlers,
}

impl ModuleSessionPrompt {
    pub(crate) fn new(sessions: SessionHandlers) -> Self {
        Self { sessions }
    }
}

impl SessionPrompt for ModuleSessionPrompt {
    fn type_into(&self, session_id: SessionId, text: &str) -> Result<MessageDelivery, RunError> {
        self.sessions
            .send_to_session
            .handle(SendToSessionCommand {
                session_id,
                text: text.to_owned(),
                submit: false,
            })
            .map(|delivery| match delivery {
                InputDelivery::Delivered => MessageDelivery::Delivered,
                InputDelivery::Queued => MessageDelivery::Queued,
            })
            .map_err(|error| match error {
                SessionError::SessionNotFound(_) => RunError::SessionNotFound(session_id),
                SessionError::SessionClosed(_) | SessionError::InputRefused { .. } => {
                    RunError::SessionUnavailable(FailureCause::new(error))
                }
                other => RunError::SendFailed(FailureCause::new(other)),
            })
    }
}
