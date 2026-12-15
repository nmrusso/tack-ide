use serde::Deserialize;

/// The run configurations of project `projectId` as worktree `worktree` (the context) has
/// them: detected in its files (or the saved change of one), then the user's own. Without a
/// worktree, only the saved ones.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListRunConfigurationsQuery {
    pub project_id: String,
    pub worktree: Option<String>,
}
