use serde::Deserialize;

/// Save a file. Refused with `FileChangedSinceRead` when its content on disk is no longer the
/// one the editor read (unless `overwrite`), so what an agent wrote is never silently
/// overwritten.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteFileCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The existing file: absolute, or relative to the root.
    pub path: String,
    /// The whole new content.
    pub content: String,
    /// The `hash` of the `FileVersion` the editor read.
    pub expected_hash: String,
    /// Save even if the file on disk is no longer that version (the user chose "Overwrite").
    pub overwrite: bool,
}
