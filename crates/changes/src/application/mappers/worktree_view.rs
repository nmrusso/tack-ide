use serde::Serialize;

use crate::domain::model::worktree::Worktree;

/// A worktree of the repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeView {
    pub root: String,
    /// `null` when detached (or bare).
    pub branch: Option<String>,
    /// The commit checked out; `null` before the first commit.
    pub head: Option<String>,
    /// The repository's own folder, as opposed to a linked worktree.
    pub main: bool,
    /// Whether its folder is there to read (not bare, not deleted).
    pub available: bool,
}

impl From<&Worktree> for WorktreeView {
    fn from(worktree: &Worktree) -> Self {
        Self {
            root: worktree.root.display().to_string(),
            branch: worktree.branch.clone(),
            head: worktree.head.clone(),
            main: worktree.main,
            available: worktree.has_checkout(),
        }
    }
}
