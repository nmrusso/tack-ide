use serde::Serialize;

use crate::application::mappers::change_status_view::ChangeStatusView;
use crate::domain::model::file_change::FileChange;

/// A changed file as the UI lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileChangeView {
    /// Relative to the worktree root.
    pub path: String,
    /// The path before a rename.
    pub previous_path: Option<String>,
    pub status: ChangeStatusView,
    /// Lines added; `null` for a binary file, or one whose content was not read.
    pub additions: Option<u32>,
    /// Lines removed; `null` when `additions` is.
    pub deletions: Option<u32>,
}

impl From<&FileChange> for FileChangeView {
    fn from(change: &FileChange) -> Self {
        Self {
            path: change.path().to_string(),
            previous_path: change.previous_path().map(ToString::to_string),
            status: change.status().into(),
            additions: change.lines().map(|lines| lines.added),
            deletions: change.lines().map(|lines| lines.removed),
        }
    }
}

pub(crate) fn file_change_views(changes: &[FileChange]) -> Vec<FileChangeView> {
    changes.iter().map(FileChangeView::from).collect()
}
