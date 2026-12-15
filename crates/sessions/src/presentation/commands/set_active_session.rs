use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::set_active_session_command::SetActiveSessionCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Tells the app which session the user is looking at (call on every tab switch): that one
/// gets no OS notifications.
#[tauri::command]
pub fn set_active_session(
    sessions: State<'_, SessionHandlers>,
    command: SetActiveSessionCommand,
) -> Result<(), SessionCommandError> {
    sessions.set_active_session.handle(command).report_failure()
}
