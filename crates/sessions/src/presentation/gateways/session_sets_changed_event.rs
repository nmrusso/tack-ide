use serde::Serialize;

use crate::domain::events::session_sets_changed::SessionSetsChanged;

/// A project's session sets changed (`session-sets-changed`): one was saved, updated, renamed,
/// deleted or restored. Fetch `listSessionSets` for that project again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "session-sets-changed")]
pub struct SessionSetsChangedEvent {
    pub project_id: String,
}

impl From<SessionSetsChanged> for SessionSetsChangedEvent {
    fn from(changed: SessionSetsChanged) -> Self {
        Self {
            project_id: changed.project_id.to_string(),
        }
    }
}
