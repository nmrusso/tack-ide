use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::close_session_command::CloseSessionCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Closes a session and ends its terminal's whole process session; closing a closed one does
/// nothing.
#[tauri::command]
pub async fn close_session(
    sessions: State<'_, SessionHandlers>,
    command: CloseSessionCommand,
) -> Result<(), SessionCommandError> {
    let handler = sessions.close_session.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
