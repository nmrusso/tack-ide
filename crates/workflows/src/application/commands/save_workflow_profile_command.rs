use serde::Deserialize;

use crate::application::commands::workflow_profile_draft::WorkflowProfileDraft;
use crate::application::mappers::workflow_preset_view::WorkflowPresetView;

/// Set a project's workflow in the app (never in the repository): a bundled `preset`, or a
/// `profile` of the user's own (exactly one of them).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveWorkflowProfileCommand {
    pub project_id: String,
    #[serde(default)]
    #[specta(optional)]
    pub preset: Option<WorkflowPresetView>,
    #[serde(default)]
    #[specta(optional)]
    pub profile: Option<WorkflowProfileDraft>,
}
