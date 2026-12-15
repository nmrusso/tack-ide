use serde::Serialize;

use crate::application::mappers::workflow_feature_view::WorkflowFeatureView;

/// The feature folders of the profile in effect at a working tree, most recently changed first.
/// Empty with `dir` `null` when the profile has no `{feature}` (no picker).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowFeaturesView {
    /// The folder holding them, relative to the root.
    pub dir: Option<String>,
    pub features: Vec<WorkflowFeatureView>,
    /// The one in use.
    pub current: Option<String>,
    /// The one named like the branch, if any (otherwise the most recent one is in use).
    pub branch_feature: Option<String>,
}
