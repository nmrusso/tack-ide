use serde::{Deserialize, Serialize};

use crate::application::mappers::refresh_reason_view::RefreshReasonView;
use crate::domain::events::changes_updated::ChangesUpdated;

/// `ChangesUpdated` as a typed Tauri event for the UI (`changes-updated`): read the changes of
/// `root` (and the overview of `repository`) again.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "changes-updated")]
pub struct ChangesUpdatedEvent {
    /// The worktree's root.
    pub root: String,
    /// The repository's common git dir.
    pub repository: String,
    pub reasons: Vec<RefreshReasonView>,
}

impl From<ChangesUpdated> for ChangesUpdatedEvent {
    fn from(event: ChangesUpdated) -> Self {
        Self {
            root: event.root.display().to_string(),
            repository: event.repository.display().to_string(),
            reasons: event.reasons.into_iter().map(Into::into).collect(),
        }
    }
}
