use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::save_session_for_later_command::SaveSessionForLaterCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Saves one open session for later under its own name, then closes it (its process stops, its
/// conversation stays resumable). The project's other sessions are not touched; when it cannot be
/// saved nothing is closed. Announced as `session-sets-changed`.
#[tauri::command]
pub async fn save_session_for_later(
    sessions: State<'_, SessionHandlers>,
    command: SaveSessionForLaterCommand,
) -> Result<SessionSetView, SessionCommandError> {
    let handler = sessions.save_session_for_later.clone();
    // It writes the database and stops a process: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
