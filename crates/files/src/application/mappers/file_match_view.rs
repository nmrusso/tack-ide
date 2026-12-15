use serde::Serialize;

/// A file found by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileMatchView {
    /// The file's name.
    pub name: String,
    /// Absolute path.
    pub path: String,
    /// Path relative to the root (what the finder shows).
    pub relative_path: String,
}
