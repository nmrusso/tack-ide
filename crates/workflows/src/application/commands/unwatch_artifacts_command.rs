use serde::Deserialize;

/// Stop following the artifacts of a working tree.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UnwatchArtifactsCommand {
    /// Absolute path of the working tree, as given to `WatchArtifacts`.
    pub root: String,
}
