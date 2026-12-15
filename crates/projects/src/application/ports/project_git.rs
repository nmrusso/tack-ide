use std::path::{Path, PathBuf};

use crate::domain::model::worktree_name::WorktreeName;
use crate::domain::types::project_error::ProjectError;
use crate::domain::types::project_worktree::ProjectWorktree;

/// Port: what git says about a project's repository, and the one change the app makes to it
/// (adding a worktree). Every call is blocking.
pub trait ProjectGit: Send + Sync {
    /// The folder every worktree of `root`'s repository shares (`git rev-parse
    /// --git-common-dir`, canonical); `None` when `root` is not in a git repository.
    ///
    /// # Errors
    ///
    /// A `ProjectError` when git cannot run or fails.
    fn repository_of(&self, root: &Path) -> Result<Option<PathBuf>, ProjectError>;

    /// Every worktree of `root`'s repository, the main one first (bare ones left out).
    ///
    /// # Errors
    ///
    /// A `ProjectError` when git cannot run or fails.
    fn worktrees(&self, root: &Path) -> Result<Vec<ProjectWorktree>, ProjectError>;

    /// Whether `root`'s repository has a local branch named `name`.
    ///
    /// # Errors
    ///
    /// A `ProjectError` when git cannot run or fails.
    fn branch_exists(&self, root: &Path, name: &WorktreeName) -> Result<bool, ProjectError>;

    /// Adds a worktree at `path` on a new branch `name` started from `root`'s `HEAD`.
    ///
    /// # Errors
    ///
    /// A `ProjectError` when git refuses (the branch exists, the folder is not empty) or cannot
    /// run.
    fn add_worktree(
        &self,
        root: &Path,
        path: &Path,
        name: &WorktreeName,
    ) -> Result<(), ProjectError>;
}
