use serde::Deserialize;

/// Move a file or folder to the system trash (the UI confirms folders first).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteEntryCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The entry: absolute, or relative to the root. A symlink is trashed itself, never its
    /// target.
    pub path: String,
}
