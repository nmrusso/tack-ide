use serde::Serialize;

use crate::domain::types::entry_kind::EntryKind;

/// `"file"` or `"directory"` (of the target, for a symlink).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum EntryKindView {
    File,
    Directory,
}

impl From<EntryKind> for EntryKindView {
    fn from(kind: EntryKind) -> Self {
        match kind {
            EntryKind::File => Self::File,
            EntryKind::Directory => Self::Directory,
        }
    }
}
