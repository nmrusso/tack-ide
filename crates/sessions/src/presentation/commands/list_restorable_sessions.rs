use tauri::State;

use crate::application::mappers::restorable_session_view::RestorableSessionView;
use crate::application::queries::list_restorable_sessions_query::ListRestorableSessionsQuery;
use crate::wiring::SessionHandlers;

/// The sessions the previous run left open (the restore dialog), in tab order: each with its
/// project, provider, name, last activity and whether it can be restored (`restorable`, and
/// `notRestorableReason` when not).
#[tauri::command]
pub fn list_restorable_sessions(
    sessions: State<'_, SessionHandlers>,
) -> Vec<RestorableSessionView> {
    sessions
        .list_restorable_sessions
        .handle(ListRestorableSessionsQuery {})
}
