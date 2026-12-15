use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::rename_session_command::RenameSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Renames a session (trimmed, 1–60 characters).
#[tauri::command]
pub async fn rename_session(
    sessions: State<'_, SessionHandlers>,
    command: RenameSessionCommand,
) -> Result<SessionView, SessionCommandError> {
    let handler = sessions.rename_session.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
