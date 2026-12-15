use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::delete_session_set_command::DeleteSessionSetCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Deletes a session set (its sessions are not touched). Announced as `session-sets-changed`.
#[tauri::command]
pub async fn delete_session_set(
    sessions: State<'_, SessionHandlers>,
    command: DeleteSessionSetCommand,
) -> Result<(), SessionCommandError> {
    let handler = sessions.delete_session_set.clone();
    // It writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
