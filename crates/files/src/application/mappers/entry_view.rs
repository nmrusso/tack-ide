use std::path::Path;

use serde::Serialize;

use crate::application::mappers::entry_kind_view::EntryKindView;
use crate::domain::types::entry_kind::EntryKind;

/// The entry a create, rename, move or duplicate produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct EntryView {
    pub name: String,
    /// Absolute path.
    pub path: String,
    pub kind: EntryKindView,
}

impl EntryView {
    pub(crate) fn new(path: &Path, kind: EntryKind) -> Self {
        Self {
            name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: path.display().to_string(),
            kind: kind.into(),
        }
    }
}
