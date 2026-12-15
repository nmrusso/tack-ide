use std::path::{Path, PathBuf};

use crate::application::services::tracked_pull_requests::TrackedPullRequests;
use crate::application::services::worktree_branches::WorktreeBranches;
use crate::domain::model::branch_key::BranchKey;
use crate::domain::types::pulls_error::PullsError;

/// The branch whose pull request a folder's is: the one its worktree is on, or was on for a
/// tracked worktree removed since.
#[derive(Clone)]
pub(crate) struct BranchLookup {
    branches: WorktreeBranches,
    tracked: TrackedPullRequests,
}

impl BranchLookup {
    pub(crate) fn new(branches: WorktreeBranches, tracked: TrackedPullRequests) -> Self {
        Self { branches, tracked }
    }

    /// The branch and the worktree `folder` is in; `None` outside git, on a detached `HEAD` or
    /// on the repository's default branch.
    pub(crate) fn of(&self, folder: &Path) -> Result<Option<(BranchKey, PathBuf)>, PullsError> {
        let Some(location) = self.branches.locate(folder)? else {
            return Ok(self.tracked.update(|tracker, _| tracker.branch_at(folder)));
        };
        let branch = self.branches.feature_branch(&location.root)?;
        Ok(branch.map(|branch| (BranchKey::new(location.repository, branch), location.root)))
    }
}
