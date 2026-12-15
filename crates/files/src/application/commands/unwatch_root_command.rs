use serde::Deserialize;

/// Stop reporting changes under a root (once every watcher of it stopped).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UnwatchRootCommand {
    /// The root given to `watch_root`.
    pub root: String,
}
