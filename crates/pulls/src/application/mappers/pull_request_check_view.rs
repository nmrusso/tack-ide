use serde::Serialize;

use crate::application::mappers::check_state_view::CheckStateView;
use crate::domain::model::pull_request_check::PullRequestCheck;

/// One CI check for the UI. Times are RFC 3339 as the host gave them (the duration is
/// `completedAt − startedAt`, or since `startedAt` while pending).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestCheckView {
    pub name: String,
    pub state: CheckStateView,
    /// The host's own word, lowercase (`success`, `failure`, `timed_out`, `in_progress`…).
    pub conclusion: Option<String>,
    /// Its details page (opens in the browser).
    pub url: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

impl From<&PullRequestCheck> for PullRequestCheckView {
    fn from(check: &PullRequestCheck) -> Self {
        Self {
            name: check.name.clone(),
            state: check.state.into(),
            conclusion: check.conclusion.clone(),
            url: check.url.clone(),
            started_at: check.started_at.clone(),
            completed_at: check.completed_at.clone(),
        }
    }
}
