use std::path::Path;
use std::sync::Arc;

use crate::application::ports::git::Git;
use crate::domain::model::base_branch::BaseBranch;
use crate::domain::model::change_set::ChangeSet;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::revision::Revision;
use crate::domain::repositories::base_branch_repository::BaseBranchRepository;
use crate::domain::types::changes_error::ChangesError;

/// Reads the two groups of changes of a worktree, shared by every handler that lists changes.
pub(crate) struct ChangeSetReader {
    git: Arc<dyn Git>,
    bases: Arc<dyn BaseBranchRepository>,
}

impl ChangeSetReader {
    pub(crate) fn new(git: Arc<dyn Git>, bases: Arc<dyn BaseBranchRepository>) -> Self {
        Self { git, bases }
    }

    /// The base branch chosen for `repository`, `main` by default.
    pub(crate) fn base_of(&self, repository: &Path) -> BaseBranch {
        self.bases.get(repository).unwrap_or_default()
    }

    /// The commit the base branch is at, looked up locally and then on `origin`.
    pub(crate) fn resolve_base(
        &self,
        worktree: &OpenedWorktree,
        base: &BaseBranch,
    ) -> Result<Option<String>, ChangesError> {
        for candidate in base.candidates() {
            if let Some(commit) = self.git.resolve_commit(worktree, &candidate)? {
                return Ok(Some(commit));
            }
        }
        Ok(None)
    }

    /// Uncommitted (working tree vs `HEAD`) and on the branch (`HEAD` vs its merge-base with
    /// `base`) changes of `worktree`. With no base or no shared history the branch group is empty.
    pub(crate) fn read(
        &self,
        worktree: &OpenedWorktree,
        base: &BaseBranch,
    ) -> Result<ChangeSet, ChangesError> {
        let branch = self.git.current_branch(worktree.root())?;
        let head = self.git.resolve_commit(worktree, &Revision::head())?;
        let uncommitted = self.git.uncommitted_changes(worktree)?;
        let merge_base = match (&head, self.resolve_base(worktree, base)?) {
            (Some(head), Some(base_commit)) => self.git.merge_base(worktree, head, &base_commit)?,
            _ => None,
        };
        let on_branch = match (&merge_base, &head) {
            (Some(merge_base), Some(head)) => {
                self.git.committed_changes(worktree, merge_base, head)?
            }
            _ => Vec::new(),
        };
        Ok(ChangeSet {
            root: worktree.root().to_path_buf(),
            branch,
            head,
            base: base.clone(),
            merge_base,
            uncommitted,
            on_branch,
        })
    }
}
