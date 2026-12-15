use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::send_to_session_command::SendToSessionCommand;
use crate::application::commands::type_into_session_command::TypeIntoSessionCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Types text into a session's prompt for the user to finish (a `/skill `, a prompt template):
/// `SendToSession` without submitting it (a bracketed paste, no Enter).
#[tauri::command]
pub async fn type_into_session(
    sessions: State<'_, SessionHandlers>,
    command: TypeIntoSessionCommand,
) -> Result<(), SessionCommandError> {
    let handler = sessions.send_to_session.clone();
    // It takes the module's lock and writes to the terminal: off the async workers.
    shared::run_blocking(move || {
        let command = SendToSessionCommand::try_from(command)?;
        handler.handle(command)?;
        Ok::<_, SessionCommandError>(())
    })
    .await
    .report_failure()
}
