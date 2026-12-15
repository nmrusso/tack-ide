use serde::Deserialize;

use crate::application::commands::send_to_session_command::SendToSessionCommand;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Type text into a session's prompt for the user to finish (a `/skill `, a prompt template):
/// the UI's way to `SendToSession`, pasted and never submitted.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TypeIntoSessionCommand {
    pub session_id: String,
    pub text: String,
}

/// Typing is sending without the Enter. Fails with `InvalidId`.
impl TryFrom<TypeIntoSessionCommand> for SendToSessionCommand {
    type Error = SessionError;

    fn try_from(command: TypeIntoSessionCommand) -> Result<Self, Self::Error> {
        Ok(Self {
            session_id: session_id(&command.session_id)?,
            text: command.text,
            submit: false,
        })
    }
}
