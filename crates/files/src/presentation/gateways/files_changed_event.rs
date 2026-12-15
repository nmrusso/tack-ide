use serde::{Deserialize, Serialize};

use crate::domain::events::files_changed::FilesChanged;

/// `FilesChanged` as a typed Tauri event for the UI: refresh the listed folders that contain
/// (or are) one of `paths`, and reload open files among them. When `paths` is just `root`,
/// refresh everything.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
pub struct FilesChangedEvent {
    /// The canonical root, as `watch_root` returned it.
    pub root: String,
    /// Absolute paths that were created, modified, removed or renamed.
    pub paths: Vec<String>,
}

impl From<FilesChanged> for FilesChangedEvent {
    fn from(event: FilesChanged) -> Self {
        Self {
            root: event.root.as_path().display().to_string(),
            paths: event
                .paths
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
        }
    }
}
