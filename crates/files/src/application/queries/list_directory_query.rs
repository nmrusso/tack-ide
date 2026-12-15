use serde::Deserialize;

/// The entries of one folder of the tree (lazy: one level), in tree order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListDirectoryQuery {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The folder: absolute, or relative to the root; empty for the root itself.
    pub path: String,
    /// Include dot-files and dot-folders.
    pub show_hidden: bool,
    /// Include entries matched by `.gitignore` and the other ignore rules.
    pub show_ignored: bool,
}
