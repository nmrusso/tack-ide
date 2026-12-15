use serde::Serialize;

use crate::application::mappers::file_status_view::FileStatusView;
use crate::domain::model::file_status_entry::FileStatusEntry;

/// A file of the worktree that is not clean.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileStatusEntryView {
    /// Relative to the worktree root.
    pub path: String,
    pub status: FileStatusView,
    /// Some of its change is in the index.
    pub staged: bool,
}

impl From<&FileStatusEntry> for FileStatusEntryView {
    fn from(entry: &FileStatusEntry) -> Self {
        Self {
            path: entry.path().to_string(),
            status: entry.status().into(),
            staged: entry.is_staged(),
        }
    }
}
