use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::discard_restorable_sessions_command::DiscardRestorableSessionsCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Closes sessions the previous run left open that the user chose not to restore; they are not
/// offered again. Each one reaches the UI as `sessionChangedEvent` `closed`.
#[tauri::command]
pub async fn discard_restorable_sessions(
    sessions: State<'_, SessionHandlers>,
    command: DiscardRestorableSessionsCommand,
) -> Result<(), SessionCommandError> {
    let handler = sessions.discard_restorable_sessions.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
