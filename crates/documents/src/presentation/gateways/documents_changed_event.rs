use serde::{Deserialize, Serialize};

use crate::domain::events::documents_changed::DocumentsChanged;

/// `DocumentsChanged` as a typed Tauri event for the UI (`documents-changed`): list the documents
/// of `sessionId` again.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "documents-changed")]
pub struct DocumentsChangedEvent {
    pub session_id: String,
    /// The paths its agents wrote or named that it did not have, the most recent first: what a
    /// count of new documents adds. Empty for any other change (a known one again, one that is
    /// gone, one the user clicked).
    pub added: Vec<String>,
}

impl From<DocumentsChanged> for DocumentsChangedEvent {
    fn from(event: DocumentsChanged) -> Self {
        Self {
            session_id: event.session_id.to_string(),
            added: event
                .added
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
        }
    }
}
