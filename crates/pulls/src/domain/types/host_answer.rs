use crate::domain::model::pull_request_status::PullRequestStatus;
use crate::domain::types::host_availability::HostAvailability;

/// What the code host answered about the pull request of a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostAnswer {
    /// The branch's pull request (the open one, else the most recent).
    PullRequest(Box<PullRequestStatus>),
    /// The branch has no pull request.
    NoPullRequest,
    /// The host cannot be asked (no `gh`, not logged in, not a GitHub remote).
    Unavailable(HostAvailability),
    /// The host refused for now: too many requests.
    RateLimited,
    /// Anything else (network, timeout, an answer that cannot be read): nothing is known.
    Failed(String),
}
