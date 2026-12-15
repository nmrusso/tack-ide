use shared::ReportCommandFailure;
use tauri::State;

use crate::application::queries::suggest_session_name_query::SuggestSessionNameQuery;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::wiring::SessionHandlers;

/// The default name a new session of the provider would get in the project now ("Claude 2").
/// Only to show it: create the session with `name: null` to get it, or the next free one if it was
/// taken meanwhile.
#[tauri::command]
pub async fn suggest_session_name(
    sessions: State<'_, SessionHandlers>,
    query: SuggestSessionNameQuery,
) -> Result<String, SessionCommandError> {
    let handler = sessions.suggest_session_name.clone();
    // Waits for a session being saved: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(&query)?))
        .await
        .report_failure()
}
