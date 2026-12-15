use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::session_location_view::SessionLocationView;
use crate::application::queries::session_location_query::SessionLocationQuery;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// Where the session's agent works now (the folder its CLI last reported, else its launch
/// folder) and the branch checked out there (`null` outside git or with a detached `HEAD`), for
/// the status bar.
#[tauri::command]
pub async fn session_location(
    sessions: State<'_, SessionHandlers>,
    query: SessionLocationQuery,
) -> Result<SessionLocationView, SessionCommandError> {
    let handler = sessions.session_location.clone();
    // git runs (bounded by its timeout): keep it off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
