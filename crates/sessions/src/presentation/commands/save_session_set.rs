use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::save_session_set_command::SaveSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Saves a project's open sessions (or `sessionIds`) as a new session set with the panes'
/// arrangement (`layoutJson`); with `closeSessions` they are then closed (parking: processes
/// stop, conversations stay resumable). Announced as `session-sets-changed`.
#[tauri::command]
pub async fn save_session_set(
    sessions: State<'_, SessionHandlers>,
    command: SaveSessionSetCommand,
) -> Result<SessionSetView, SessionCommandError> {
    let handler = sessions.save_session_set.clone();
    // It writes the database and may stop processes: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
