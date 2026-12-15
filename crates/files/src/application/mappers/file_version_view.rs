use serde::Serialize;

use crate::domain::model::file_version::FileVersion;

/// The version of a file's content as read or saved. Send `hash` back as `expectedHash` when
/// saving.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileVersionView {
    pub hash: String,
    /// Modification time, ms since the Unix epoch.
    #[specta(type = specta_typescript::Number)]
    pub modified_ms: u64,
}

impl From<&FileVersion> for FileVersionView {
    fn from(version: &FileVersion) -> Self {
        Self {
            hash: version.hash().to_owned(),
            modified_ms: version.modified_ms(),
        }
    }
}
