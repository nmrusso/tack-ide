use serde::Deserialize;

use crate::application::commands::workflow_profile_draft::WorkflowProfileDraft;

/// What a profile being edited would show, without saving it: its artifacts in a working tree
/// for the current (or a given) branch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewWorkflowQuery {
    pub project_id: String,
    pub profile: WorkflowProfileDraft,
    /// The working tree to preview in; the project's root when absent.
    #[serde(default)]
    #[specta(optional)]
    pub root: Option<String>,
    /// The branch the paths resolve with; the one checked out at the root when absent.
    #[serde(default)]
    #[specta(optional)]
    pub branch: Option<String>,
    /// The feature folder picked; the profile's rule decides when absent.
    #[serde(default)]
    #[specta(optional)]
    pub feature: Option<String>,
}
