use serde::Serialize;

use crate::application::mappers::workflow_preset_view::WorkflowPresetView;
use crate::application::mappers::workflow_profile_form_view::WorkflowProfileFormView;

/// A bundled preset the settings page offers, with its profile (to fill the form from).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowPresetOptionView {
    pub preset: WorkflowPresetView,
    pub name: String,
    pub profile: WorkflowProfileFormView,
}
