use serde::Serialize;

use crate::domain::events::project_trust_changed::ProjectTrustChanged;

/// `ProjectTrustChanged` as a typed Tauri event (`project-trust-changed`): the user trusted the
/// project's folder or took the trust back. Opening a language document again answers the new
/// decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "project-trust-changed")]
pub struct ProjectTrustChangedEvent {
    pub project_id: String,
    pub trusted: bool,
}

impl From<ProjectTrustChanged> for ProjectTrustChangedEvent {
    fn from(event: ProjectTrustChanged) -> Self {
        Self {
            project_id: event.project_id.to_string(),
            trusted: event.trusted,
        }
    }
}
