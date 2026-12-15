use serde::Deserialize;

/// Stop every live run (of project `projectId` only, when given).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopAllRunsCommand {
    pub project_id: Option<String>,
}
