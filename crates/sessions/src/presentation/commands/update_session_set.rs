use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::update_session_set_command::UpdateSessionSetCommand;
use crate::application::mappers::session_set_view::SessionSetView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Saves a project's open sessions (or `sessionIds`) into an existing set ("save current
/// set"), in place of what it held; with `closeSessions` they are then closed. Announced as
/// `session-sets-changed`.
#[tauri::command]
pub async fn update_session_set(
    sessions: State<'_, SessionHandlers>,
    command: UpdateSessionSetCommand,
) -> Result<SessionSetView, SessionCommandError> {
    let handler = sessions.update_session_set.clone();
    // It writes the database and may stop processes: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
