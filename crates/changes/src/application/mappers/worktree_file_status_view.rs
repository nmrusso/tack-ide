use std::path::Path;

use serde::Serialize;

use crate::application::mappers::file_status_entry_view::FileStatusEntryView;
use crate::domain::model::worktree_file_status::WorktreeFileStatus;

/// The git status of a worktree's files that are not clean, sorted by path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeFileStatusView {
    /// The worktree's root (absolute, canonical): every entry's path is relative to it.
    pub root: String,
    pub entries: Vec<FileStatusEntryView>,
    /// More files are not clean than the entries listed (the cap of a huge repository).
    pub truncated: bool,
}

impl WorktreeFileStatusView {
    pub(crate) fn of(root: &Path, status: &WorktreeFileStatus) -> Self {
        Self {
            root: root.display().to_string(),
            entries: status
                .entries()
                .iter()
                .map(FileStatusEntryView::from)
                .collect(),
            truncated: status.is_truncated(),
        }
    }
}
