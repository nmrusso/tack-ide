use shared::ReportCommandFailure;
use tauri::State;

use crate::application::queries::next_waiting_session_query::NextWaitingSessionQuery;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// The id of the next session waiting for the user after the active one, in tab order
/// (`Ctrl+Shift+J`); `null` when no other session waits.
#[tauri::command]
pub fn next_waiting_session(
    sessions: State<'_, SessionHandlers>,
    query: NextWaitingSessionQuery,
) -> Result<Option<String>, SessionCommandError> {
    sessions.next_waiting_session.handle(query).report_failure()
}
