use std::path::Path;

use serde::Serialize;

/// A snapshot the app saved (a PNG under its data folder): attach it to an annotation, show it
/// with `readPreviewSnapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewSnapshotView {
    pub path: String,
}

impl PreviewSnapshotView {
    pub(crate) fn of(path: &Path) -> Self {
        Self {
            path: path.display().to_string(),
        }
    }
}
