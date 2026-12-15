use serde::Deserialize;

/// Copy a file or folder next to itself as `name copy`, `name copy 2`…
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateEntryCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
    /// The entry: absolute, or relative to the root.
    pub path: String,
}
