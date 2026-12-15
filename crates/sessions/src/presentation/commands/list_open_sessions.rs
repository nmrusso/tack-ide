use tauri::State;

use crate::application::mappers::session_view::SessionView;
use crate::application::queries::list_open_sessions_query::ListOpenSessionsQuery;
use crate::wiring::SessionHandlers;

/// The open sessions, in tab order.
#[tauri::command]
pub fn list_open_sessions(sessions: State<'_, SessionHandlers>) -> Vec<SessionView> {
    sessions.list_open_sessions.handle(ListOpenSessionsQuery {})
}
