use serde::Deserialize;

/// Follow the artifacts of a working tree: `ArtifactsChanged` is published when one changes.
/// Watching the same root again replaces its scope (e.g. after the branch changed).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchArtifactsCommand {
    /// Absolute path of the working tree.
    pub root: String,
    /// The branch the paths resolve with; the one checked out at `root` when absent.
    pub branch: Option<String>,
    pub session_name: Option<String>,
    /// The feature folder picked (the Artifacts header's picker); the profile's rule decides
    /// when absent.
    #[serde(default)]
    #[specta(optional)]
    pub feature: Option<String>,
    /// The ticket to resolve with (the one `resolveSessionWorkflow` answered, or picked); detected
    /// again when absent or when its folder is gone.
    #[serde(default)]
    #[specta(optional)]
    pub ticket: Option<String>,
}
