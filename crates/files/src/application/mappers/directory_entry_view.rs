use serde::Serialize;

use crate::application::mappers::entry_kind_view::EntryKindView;
use crate::domain::model::directory_entry::DirectoryEntry;

/// One row of the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntryView {
    pub name: String,
    /// Absolute path (inside the root's canonical path).
    pub path: String,
    pub kind: EntryKindView,
    /// The entry is a symlink (`kind` is what it points to).
    pub symlink: bool,
    /// A dot-file or dot-folder.
    pub hidden: bool,
    /// Matched by `.gitignore` or another ignore rule.
    pub ignored: bool,
    /// Bytes (0 for folders).
    #[specta(type = specta_typescript::Number)]
    pub size: u64,
}

impl From<&DirectoryEntry> for DirectoryEntryView {
    fn from(entry: &DirectoryEntry) -> Self {
        Self {
            name: entry.name.clone(),
            path: entry.path.display().to_string(),
            kind: entry.kind.into(),
            symlink: entry.symlink,
            hidden: entry.is_hidden(),
            ignored: entry.is_ignored(),
            size: entry.size,
        }
    }
}
