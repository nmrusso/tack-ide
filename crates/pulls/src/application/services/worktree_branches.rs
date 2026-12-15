use std::path::Path;
use std::sync::Arc;

use changes::{ChangesError, Git, GitLocation};

use crate::domain::types::pulls_error::PullsError;

/// Which worktree a folder is in and which branch it is on, through the Changes module's `Git`.
#[derive(Clone)]
pub(crate) struct WorktreeBranches {
    git: Arc<dyn Git>,
}

impl WorktreeBranches {
    pub(crate) fn new(git: Arc<dyn Git>) -> Self {
        Self { git }
    }

    /// The worktree `folder` is in; `None` when it is not in one (or is gone).
    pub(crate) fn locate(&self, folder: &Path) -> Result<Option<GitLocation>, PullsError> {
        match self.git.locate(folder) {
            Ok(location) => Ok(Some(location)),
            Err(ChangesError::NotAGitRepository(_) | ChangesError::DirectoryNotFound(_)) => {
                Ok(None)
            }
            Err(error) => Err(PullsError::Git(error.to_string())),
        }
    }

    /// The branch to look for a pull request of at `root`: `None` when `HEAD` is detached or on
    /// the repository's default branch.
    pub(crate) fn feature_branch(&self, root: &Path) -> Result<Option<String>, PullsError> {
        let Some(branch) = self.branch(root)? else {
            return Ok(None);
        };
        let default = self.default_branch(root)?;
        Ok((default.as_deref() != Some(branch.as_str())).then_some(branch))
    }

    /// The repository's default branch (`origin/HEAD`, else `main` or `master`).
    pub(crate) fn default_branch(&self, root: &Path) -> Result<Option<String>, PullsError> {
        self.git
            .default_branch(root)
            .map_err(|error| PullsError::Git(error.to_string()))
    }

    /// The branch checked out at `root`; `None` when `HEAD` is detached.
    pub(crate) fn branch(&self, root: &Path) -> Result<Option<String>, PullsError> {
        self.git
            .current_branch(root)
            .map_err(|error| PullsError::Git(error.to_string()))
    }
}
