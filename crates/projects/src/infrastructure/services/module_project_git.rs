use std::path::{Path, PathBuf};
use std::sync::Arc;

use changes::{ChangesError, Git, OpenedWorktree, Revision};

use crate::application::ports::project_git::ProjectGit;
use crate::domain::model::worktree_name::WorktreeName;
use crate::domain::types::project_error::ProjectError;
use crate::domain::types::project_worktree::ProjectWorktree;

/// `ProjectGit` over the Changes module's git port (its contract: `Git`), so the app
/// runs git and parses `git worktree list` in one place. `adding` is the reader `add_worktree`
/// goes through (a checkout may take longer than a listing).
pub(crate) struct ModuleProjectGit {
    git: Arc<dyn Git>,
    adding: Arc<dyn Git>,
}

impl ModuleProjectGit {
    pub(crate) fn new(git: Arc<dyn Git>, adding: Arc<dyn Git>) -> Self {
        Self { git, adding }
    }
}

impl ProjectGit for ModuleProjectGit {
    fn repository_of(&self, root: &Path) -> Result<Option<PathBuf>, ProjectError> {
        match self.git.locate(root) {
            Ok(location) => Ok(Some(location.repository)),
            Err(ChangesError::NotAGitRepository(_)) => Ok(None),
            Err(ChangesError::DirectoryNotFound(path)) => Err(ProjectError::PathNotFound(path)),
            Err(error) => Err(git_error(error)),
        }
    }

    fn worktrees(&self, root: &Path) -> Result<Vec<ProjectWorktree>, ProjectError> {
        let worktrees = self.git.worktrees(root).map_err(git_error)?;
        Ok(worktrees
            .into_iter()
            .filter(|worktree| !worktree.bare)
            .map(|worktree| ProjectWorktree {
                path: worktree.root,
                branch: worktree.branch,
                head: worktree.head,
                is_main: worktree.main,
                locked: worktree.locked,
                prunable: worktree.prunable,
            })
            .collect())
    }

    fn branch_exists(&self, root: &Path, name: &WorktreeName) -> Result<bool, ProjectError> {
        let branch = Revision::new(format!("refs/heads/{name}")).map_err(git_error)?;
        Ok(self
            .git
            .resolve_commit(&OpenedWorktree::at(root), &branch)
            .map_err(git_error)?
            .is_some())
    }

    fn add_worktree(
        &self,
        root: &Path,
        path: &Path,
        name: &WorktreeName,
    ) -> Result<(), ProjectError> {
        self.adding
            .add_worktree(root, path, name.as_str())
            .map_err(git_error)
    }
}

fn git_error(error: ChangesError) -> ProjectError {
    ProjectError::Git(error.to_string())
}
