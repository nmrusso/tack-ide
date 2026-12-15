use std::path::PathBuf;

use crate::domain::model::repo_path::RepoPath;

/// A file changed in two or more worktrees at once: a merge conflict in the making.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtRiskFile {
    pub path: RepoPath,
    /// The roots of the worktrees that changed it, in worktree-list order.
    pub worktrees: Vec<PathBuf>,
}
