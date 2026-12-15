use serde::Deserialize;

/// Write the project's profile in effect (set in the app or detected) to the repository as
/// `.tack/workflow.toml`; never overwrites one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportWorkflowToRepoCommand {
    pub project_id: String,
}
