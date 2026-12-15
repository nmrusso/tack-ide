use serde::{Deserialize, Serialize};

use crate::domain::events::artifacts_changed::ArtifactsChanged;

/// `ArtifactsChanged` as a typed Tauri event for the UI: refetch the panel of `root`.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
pub struct ArtifactsChangedEvent {
    /// The watched working tree, as given to `watch_artifacts`.
    pub root: String,
    /// What changed, relative to `root`.
    pub paths: Vec<String>,
}

impl From<ArtifactsChanged> for ArtifactsChangedEvent {
    fn from(event: ArtifactsChanged) -> Self {
        Self {
            root: event.root.display().to_string(),
            paths: event.paths,
        }
    }
}
