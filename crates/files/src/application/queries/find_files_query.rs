use serde::Deserialize;

/// Find files under the root by name (fuzzy), best matches first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FindFilesQuery {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// What the user typed; its characters must appear in order in the file's path.
    pub query: String,
    /// Most results, at most 200; 0 for the default (50).
    pub limit: u32,
    /// Include dot-files and files inside dot-folders.
    pub show_hidden: bool,
    /// Include files matched by the ignore rules.
    pub show_ignored: bool,
}
