use crate::application::commands::close_session_command::CloseSessionCommand;
use crate::application::services::session_closing::SessionClosing;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Closes a session and stops its terminal (its whole process session); publishes
/// `SessionClosed`. Closing a closed session does nothing.
#[derive(Clone)]
pub struct CloseSessionHandler {
    closing: SessionClosing,
}

impl CloseSessionHandler {
    pub(crate) fn new(closing: SessionClosing) -> Self {
        Self { closing }
    }

    pub fn handle(&self, command: CloseSessionCommand) -> Result<(), SessionError> {
        self.closing.close(session_id(&command.session_id)?)
    }
}
