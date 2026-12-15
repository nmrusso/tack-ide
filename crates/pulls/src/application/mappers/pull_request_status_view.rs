use serde::Serialize;

use crate::application::mappers::checks_summary_view::ChecksSummaryView;
use crate::application::mappers::mergeable_view::MergeableView;
use crate::application::mappers::pull_request_check_view::PullRequestCheckView;
use crate::application::mappers::pull_request_state_view::PullRequestStateView;
use crate::application::mappers::review_decision_view::ReviewDecisionView;
use crate::domain::model::pull_request_status::PullRequestStatus;

/// A pull request for the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestStatusView {
    pub number: u32,
    pub title: String,
    /// Its page (opens in the browser).
    pub url: String,
    pub state: PullRequestStateView,
    pub is_draft: bool,
    pub head_branch: String,
    pub base_branch: String,
    /// The last commit pushed to it; `null` when GitHub did not say.
    pub head_commit: Option<String>,
    /// Failing first, then pending, passing and skipped; by name within each.
    pub checks: Vec<PullRequestCheckView>,
    pub checks_summary: ChecksSummaryView,
    /// `null` when the repository asks for no review.
    pub review_decision: Option<ReviewDecisionView>,
    /// Review threads nobody resolved; `null` when unknown (not asked for a closed or merged
    /// pull request, or GitHub did not say).
    pub unresolved_threads: Option<u32>,
    pub mergeable: MergeableView,
    /// RFC 3339.
    pub updated_at: Option<String>,
}

impl From<&PullRequestStatus> for PullRequestStatusView {
    fn from(status: &PullRequestStatus) -> Self {
        Self {
            number: status.number,
            title: status.title.clone(),
            url: status.url.clone(),
            state: status.state.into(),
            is_draft: status.is_draft,
            head_branch: status.head_branch.clone(),
            base_branch: status.base_branch.clone(),
            head_commit: status.head_commit.clone(),
            checks: status
                .checks_by_state()
                .into_iter()
                .map(PullRequestCheckView::from)
                .collect(),
            checks_summary: status.checks_summary().into(),
            review_decision: status.review_decision.map(ReviewDecisionView::from),
            unresolved_threads: status.unresolved_threads,
            mergeable: status.mergeable.into(),
            updated_at: status.updated_at.clone(),
        }
    }
}
