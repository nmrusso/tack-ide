use serde::Deserialize;

/// The feature folders of the profile in effect at a working tree and the one in use (the
/// Artifacts header's picker).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListWorkflowFeaturesQuery {
    pub root: String,
    /// The session's branch; the one checked out at `root` when absent.
    #[serde(default)]
    #[specta(optional)]
    pub branch: Option<String>,
    /// The folder picked; the profile's rule decides when absent.
    #[serde(default)]
    #[specta(optional)]
    pub feature: Option<String>,
}
