use std::path::Path;

use crate::domain::model::worktree::Worktree;
use crate::domain::types::workflow_error::WorkflowError;

/// Port: what git says about a working tree.
pub trait WorktreeInspector: Send + Sync {
    /// The branch checked out at `root`; `None` when detached or not a git repository.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when git cannot run or fails.
    fn current_branch(&self, root: &Path) -> Result<Option<String>, WorkflowError>;

    /// Every working tree of the repository `root` belongs to, the main one first; empty when
    /// `root` is not in a git repository.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when git cannot run or fails.
    fn worktrees(&self, root: &Path) -> Result<Vec<Worktree>, WorkflowError>;

    /// The files (relative to `root`, `/`-separated) the working tree at `root` added, modified
    /// or renamed since it forked from the repository's default branch, committed or not
    /// (untracked included, deleted left out); empty outside git.
    ///
    /// # Errors
    ///
    /// A `WorkflowError` when git cannot run or fails.
    fn changed_paths(&self, root: &Path) -> Result<Vec<String>, WorkflowError>;
}
