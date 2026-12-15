use serde::Deserialize;

/// Delete a saved run configuration (a user change of a detected one: the detected one is back).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteRunConfigurationCommand {
    pub project_id: String,
    pub key: String,
}
