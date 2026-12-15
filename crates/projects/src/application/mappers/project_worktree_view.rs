use serde::Serialize;

use crate::domain::types::project_worktree::ProjectWorktree;

/// A worktree of a project's repository as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProjectWorktreeView {
    /// Its folder (canonical absolute path).
    pub path: String,
    /// The branch checked out; `null` when `HEAD` is detached.
    pub branch: Option<String>,
    /// The commit checked out; `null` before the first commit.
    pub head: Option<String>,
    /// The repository's own folder (listed first), as opposed to a linked worktree.
    pub is_main: bool,
    /// Locked (`git worktree lock`).
    pub locked: bool,
    /// Its folder is gone (git can prune it).
    pub prunable: bool,
}

impl From<&ProjectWorktree> for ProjectWorktreeView {
    fn from(worktree: &ProjectWorktree) -> Self {
        Self {
            path: worktree.path.display().to_string(),
            branch: worktree.branch.clone(),
            head: worktree.head.clone(),
            is_main: worktree.is_main,
            locked: worktree.locked,
            prunable: worktree.prunable,
        }
    }
}
