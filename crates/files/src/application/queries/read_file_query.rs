use serde::Deserialize;

/// Open a file for the editor: its text and version, or why it is not shown as text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadFileQuery {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The file: absolute, or relative to the root.
    pub path: String,
}
