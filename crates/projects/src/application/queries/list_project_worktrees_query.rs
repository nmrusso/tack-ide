use serde::Deserialize;

/// The worktrees of a project's repository, listed by git now (the main one first; none outside
/// git).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListProjectWorktreesQuery {
    pub project_id: String,
}
