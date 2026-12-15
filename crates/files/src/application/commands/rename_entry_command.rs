use serde::Deserialize;

/// Rename a file or folder in place. Never replaces an existing entry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RenameEntryCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The entry: absolute, or relative to the root. A symlink is renamed itself.
    pub path: String,
    /// Its new name (one path component).
    pub new_name: String,
}
