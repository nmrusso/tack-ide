use std::path::Path;

use crate::domain::model::branch_key::BranchKey;
use crate::domain::types::host_answer::HostAnswer;

/// Port: where pull requests live (GitHub, through the user's `gh` CLI). Read-only: the app
/// never merges, comments or pushes. Blocking; it never fails, it answers (`HostAnswer`).
pub trait CodeHost: Send + Sync {
    /// The pull request whose head is the branch of `key`, asked from the worktree at `worktree`
    /// (its remotes say which repository), or from the repository of `key` once that folder is
    /// gone (a subagent's worktree is often removed when it ends).
    fn pull_request(&self, worktree: &Path, key: &BranchKey) -> HostAnswer;
}
