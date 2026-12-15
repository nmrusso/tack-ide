use serde::Deserialize;

/// Create an empty file in a folder of the tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateFileCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The folder to create it in: absolute, or relative to the root; empty for the root.
    pub parent: String,
    /// The new file's name (one path component).
    pub name: String,
}
