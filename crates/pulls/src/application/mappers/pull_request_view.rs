use serde::Serialize;

use crate::application::mappers::host_availability_view::HostAvailabilityView;
use crate::application::mappers::pull_request_status_view::PullRequestStatusView;
use crate::domain::model::branch_pull_request::BranchPullRequest;

/// What is known about the pull request of a branch, for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestView {
    /// The repository (its common git dir): with `branch`, what identifies the pull request.
    pub repo: String,
    pub branch: String,
    /// The roots of the worktrees sessions and subagents work in that are on this branch.
    pub worktrees: Vec<String>,
    /// `null`: the branch has no pull request, or GitHub cannot be asked (`availability`).
    pub status: Option<PullRequestStatusView>,
    pub availability: HostAvailabilityView,
}

impl From<&BranchPullRequest> for PullRequestView {
    fn from(known: &BranchPullRequest) -> Self {
        Self {
            repo: known.key.repository().display().to_string(),
            branch: known.key.branch().to_owned(),
            worktrees: known
                .worktrees
                .iter()
                .map(|root| root.display().to_string())
                .collect(),
            status: known.status.as_ref().map(PullRequestStatusView::from),
            availability: known.availability.into(),
        }
    }
}
