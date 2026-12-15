use serde::Serialize;

use crate::application::mappers::workflow_preset_option_view::WorkflowPresetOptionView;
use crate::application::mappers::workflow_preset_view::WorkflowPresetView;
use crate::application::mappers::workflow_profile_form_view::WorkflowProfileFormView;
use crate::application::mappers::workflow_source_view::WorkflowSourceView;

/// A project's workflow setup (Project settings → Artifacts).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowSetupView {
    pub project_id: String,
    /// Where the profile in effect comes from. `repo`: show it read-only with "Edit file".
    pub source: WorkflowSourceView,
    /// The preset in effect (set in the app or detected), if the profile is one.
    pub preset: Option<WorkflowPresetView>,
    /// The profile in effect; `null` when off, none, or the repository's file is invalid.
    pub profile: Option<WorkflowProfileFormView>,
    /// The convention recognized in the repository, whatever is in effect.
    pub detected: Option<WorkflowPresetView>,
    /// Absolute path of the repository's profile file in effect ("Edit file", "Export to repo"):
    /// `.tack/workflow.toml`, or the legacy one when only that exists.
    pub repo_file: String,
    /// Why the profile in effect cannot be used (an invalid repository file), if so.
    pub problem: Option<String>,
    /// The bundled presets, to pick from.
    pub presets: Vec<WorkflowPresetOptionView>,
}
