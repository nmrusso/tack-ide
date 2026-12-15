use serde::Deserialize;

/// The profile's artifacts for a session's location: their files and, for task lists, progress.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListArtifactsQuery {
    pub root: String,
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
