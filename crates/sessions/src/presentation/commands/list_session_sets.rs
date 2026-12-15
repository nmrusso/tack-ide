use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::session_set_view::SessionSetView;
use crate::application::queries::list_session_sets_query::ListSessionSetsQuery;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// A project's session sets, most recently saved first (the sidebar's "Saved sets" group and
/// the palette).
#[tauri::command]
pub async fn list_session_sets(
    sessions: State<'_, SessionHandlers>,
    query: ListSessionSetsQuery,
) -> Result<Vec<SessionSetView>, SessionCommandError> {
    let handler = sessions.list_session_sets.clone();
    // It reads the database: off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
