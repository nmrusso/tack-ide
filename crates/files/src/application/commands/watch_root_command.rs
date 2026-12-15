use serde::Deserialize;

/// Start reporting changes under a root as `filesChangedEvent` (debounced).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchRootCommand {
    /// Absolute path of the tree root; nothing outside it can be touched.
    pub root: String,
}
