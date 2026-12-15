use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::rename_session_set_command::RenameSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Renames a session set. Announced as `session-sets-changed`.
#[tauri::command]
pub async fn rename_session_set(
    sessions: State<'_, SessionHandlers>,
    command: RenameSessionSetCommand,
) -> Result<SessionSetView, SessionCommandError> {
    let handler = sessions.rename_session_set.clone();
    // It writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
