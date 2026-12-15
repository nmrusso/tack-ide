use serde::Deserialize;

/// Create a worktree of a project's repository at `<root>/.claude/worktrees/<name>`, on a new
/// branch `name` started from the root's `HEAD`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectWorktreeCommand {
    pub project_id: String,
    pub name: String,
}
