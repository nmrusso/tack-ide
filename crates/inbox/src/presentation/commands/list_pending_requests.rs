use tauri::State;

use crate::application::mappers::pending_request_view::PendingRequestView;
use crate::application::queries::list_pending_requests_query::ListPendingRequestsQuery;
use crate::wiring::InboxHandlers;

/// Every pending request of every session, oldest first; changes arrive as
/// `pendingRequestsChanged`.
// Synchronous: it only touches memory.
#[tauri::command]
pub fn list_pending_requests(
    inbox: State<'_, InboxHandlers>,
    query: ListPendingRequestsQuery,
) -> Vec<PendingRequestView> {
    inbox.list_pending_requests.handle(query)
}
