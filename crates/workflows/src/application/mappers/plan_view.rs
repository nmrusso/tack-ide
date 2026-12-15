use serde::Serialize;

use crate::application::mappers::task_progress_view::TaskProgressView;

/// A plan of the plans index: which working tree it was read from and its progress.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub artifact_id: String,
    pub label: String,
    /// Relative to `worktreePath`.
    pub path: String,
    /// Absolute path of the working tree the plan was read from.
    pub worktree_path: String,
    /// The branch checked out in that working tree.
    pub branch: Option<String>,
    pub is_main_worktree: bool,
    /// The working tree's own branch is this plan's (vs. a copy inherited from another branch).
    pub owned: bool,
    /// The ticket (or branch) named by the plan's path.
    pub ticket: Option<String>,
    pub progress: TaskProgressView,
}
