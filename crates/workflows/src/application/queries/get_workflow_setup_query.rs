use serde::Deserialize;

/// How a project's workflow is set up: where the profile in effect comes from, the profile, the
/// detected convention and the presets (Project settings → Artifacts).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetWorkflowSetupQuery {
    pub project_id: String,
}
