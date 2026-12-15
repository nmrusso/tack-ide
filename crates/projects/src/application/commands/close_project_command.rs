use serde::Deserialize;

/// Close an open project.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloseProjectCommand {
    pub project_id: String,
}
