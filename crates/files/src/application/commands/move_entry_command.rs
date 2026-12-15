use serde::Deserialize;

/// Move a file or folder into another folder of the tree (drag & drop). Never replaces an
/// existing entry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MoveEntryCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The entry: absolute, or relative to the root. A symlink is moved itself.
    pub path: String,
    /// The folder to move it into: absolute, or relative to the root; empty for the root.
    pub target_dir: String,
}
