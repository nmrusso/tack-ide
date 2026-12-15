use std::path::PathBuf;

use crate::domain::model::branch_key::BranchKey;
use crate::domain::model::pull_request_status::PullRequestStatus;
use crate::domain::types::host_availability::HostAvailability;

/// What is known about the pull request of a branch: the pull request (`None`: the branch has
/// none, or the host could not be asked — `availability` says which) and the tracked worktrees
/// on that branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchPullRequest {
    pub key: BranchKey,
    /// The tracked worktrees (sessions' and subagents') on the branch, by root; may be empty
    /// for a branch only asked about.
    pub worktrees: Vec<PathBuf>,
    pub status: Option<PullRequestStatus>,
    pub availability: HostAvailability,
}
