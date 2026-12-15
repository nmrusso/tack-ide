use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::reorder_sessions_command::ReorderSessionsCommand;
use crate::application::mappers::session_view::SessionView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Puts the listed sessions' tabs in the given order (they swap among their own positions);
/// returns every open session in its new order.
#[tauri::command]
pub async fn reorder_sessions(
    sessions: State<'_, SessionHandlers>,
    command: ReorderSessionsCommand,
) -> Result<Vec<SessionView>, SessionCommandError> {
    let handler = sessions.reorder_sessions.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
