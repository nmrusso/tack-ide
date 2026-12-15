use crate::domain::model::branch_pull_request::BranchPullRequest;

/// What is known about the pull request of a branch changed (it appeared, its checks, reviews
/// or state moved, the host became unavailable), or other tracked worktrees are on that branch
/// now. `pull_request` is what is known after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestChanged {
    pub pull_request: BranchPullRequest,
}
