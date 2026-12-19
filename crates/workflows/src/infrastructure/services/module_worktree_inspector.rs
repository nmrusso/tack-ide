use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use changes::{ChangeStatus, ChangesError, FileStatus, Git, OpenedWorktree, Revision};
use shared::{AbsolutePath, FailureCause};

use crate::application::ports::worktree_inspector::WorktreeInspector;
use crate::domain::model::worktree::Worktree;
use crate::domain::types::workflow_error::WorkflowError;

/// `WorktreeInspector` over the Changes module's git port (its contract: `Git`), so the
/// app runs git and parses `git worktree list` in one place. What git refuses to answer (the
/// folder is not in a repository) is no branch and no worktrees; git that cannot run or does
/// not finish in time is an error.
pub(crate) struct ModuleWorktreeInspector {
    git: Arc<dyn Git>,
}

impl ModuleWorktreeInspector {
    pub(crate) fn new(git: Arc<dyn Git>) -> Self {
        Self { git }
    }
}

impl WorktreeInspector for ModuleWorktreeInspector {
    fn current_branch(&self, root: &Path) -> Result<Option<String>, WorkflowError> {
        match self.git.current_branch(root) {
            Ok(branch) => Ok(branch),
            Err(error) if git_said_no(&error) => Ok(None),
            Err(error) => Err(WorkflowError::Git(FailureCause::new(error))),
        }
    }

    fn worktrees(&self, root: &Path) -> Result<Vec<Worktree>, WorkflowError> {
        match self.git.worktrees(root) {
            Ok(worktrees) => Ok(worktrees
                .into_iter()
                .filter(|worktree| !worktree.bare)
                .map(|worktree| Worktree {
                    path: spelled_as_the_app_does(worktree.root),
                    branch: worktree.branch,
                    is_main: worktree.main,
                })
                .collect()),
            Err(error) if git_said_no(&error) => Ok(Vec::new()),
            Err(error) => Err(WorkflowError::Git(FailureCause::new(error))),
        }
    }

    fn changed_paths(&self, root: &Path) -> Result<Vec<String>, WorkflowError> {
        let mut paths = BTreeSet::new();
        // Read as the worktree it is in, with the trust of either (its top may be above it).
        let location = match self.git.locate(root) {
            Ok(location) => location,
            Err(error) => return said_no(Vec::new())(error),
        };
        let worktree = OpenedWorktree::of(root, &location);
        if let Some(fork) = self.fork_point(&worktree)? {
            let committed = self
                .git
                .committed_changes(&worktree, &fork, "HEAD")
                .or_else(said_no(Vec::new()))?;
            paths.extend(
                committed
                    .iter()
                    .filter(|change| change.status() != ChangeStatus::Deleted)
                    .map(|change| change.path().as_str().to_owned()),
            );
        }
        let uncommitted = self
            .git
            .file_statuses(&worktree)
            .or_else(said_no(Vec::new()))?;
        paths.extend(
            uncommitted
                .iter()
                .filter(|entry| entry.status() != FileStatus::Deleted && !entry.is_git_metadata())
                .map(|entry| entry.path().as_str().to_owned()),
        );
        Ok(paths.into_iter().collect())
    }
}

impl ModuleWorktreeInspector {
    /// Where `HEAD` forked from the default branch: the merge base with its remote-tracking
    /// branch (`origin/<default>`, the most up to date), else with the local one; `None` without
    /// a default branch or shared history.
    fn fork_point(&self, worktree: &OpenedWorktree) -> Result<Option<String>, WorkflowError> {
        let Some(base) = self
            .git
            .default_branch(worktree.root())
            .or_else(said_no(None))?
        else {
            return Ok(None);
        };
        for candidate in [format!("origin/{base}"), base] {
            let Ok(revision) = Revision::new(candidate) else {
                continue;
            };
            let Some(commit) = self
                .git
                .resolve_commit(worktree, &revision)
                .or_else(said_no(None))?
            else {
                continue;
            };
            return self
                .git
                .merge_base(worktree, &commit, "HEAD")
                .or_else(said_no(None));
        }
        Ok(None)
    }
}

/// A worktree's folder as git lists it, spelled as the app spells a folder it is given
/// (`AbsolutePath`): git on Windows writes `C:/a/b`, the app `C:\\a\\b`. As it is when it is no
/// such path.
fn spelled_as_the_app_does(root: PathBuf) -> PathBuf {
    root.to_str()
        .and_then(|text| AbsolutePath::parse(text).ok())
        .map_or(root, AbsolutePath::into_path_buf)
}

/// What git refuses to answer is `nothing`; git that cannot run or hangs is an error.
fn said_no<T>(nothing: T) -> impl FnOnce(ChangesError) -> Result<T, WorkflowError> {
    move |error| {
        if git_said_no(&error) {
            Ok(nothing)
        } else {
            Err(WorkflowError::Git(FailureCause::new(error)))
        }
    }
}

/// git ran and refused (outside a repository, or a read that needs the folder trusted: what it
/// would have told is left out, the rest stays), as opposed to git that cannot run or hangs.
fn git_said_no(error: &ChangesError) -> bool {
    matches!(
        error,
        ChangesError::GitFailed { .. }
            | ChangesError::NeedsTrust { .. }
            | ChangesError::NotAGitRepository(_)
    )
}
