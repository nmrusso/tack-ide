use serde::Serialize;

use crate::application::mappers::pending_request_view::PendingRequestView;
use crate::domain::events::pending_requests_changed::PendingRequestsChanged;

/// A session's pending requests changed, as one typed Tauri event
/// (`pending-requests-changed`): `{ sessionId, requests }`, all of that session's requests now,
/// oldest first (the UI replaces that session's list; empty: none left).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "pending-requests-changed")]
pub struct PendingRequestsChangedEvent {
    pub session_id: String,
    pub requests: Vec<PendingRequestView>,
}

impl From<&PendingRequestsChanged> for PendingRequestsChangedEvent {
    fn from(event: &PendingRequestsChanged) -> Self {
        Self {
            session_id: event.session_id.to_string(),
            requests: event
                .requests
                .iter()
                .map(PendingRequestView::from)
                .collect(),
        }
    }
}
