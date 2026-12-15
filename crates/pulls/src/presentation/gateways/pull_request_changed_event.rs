use serde::Serialize;

use crate::application::mappers::host_availability_view::HostAvailabilityView;
use crate::application::mappers::pull_request_status_view::PullRequestStatusView;
use crate::application::mappers::pull_request_view::PullRequestView;
use crate::domain::events::pull_request_changed::PullRequestChanged;

/// What is known about the pull request of a branch changed (`pull-request-changed`):
/// `{ repo, branch, worktrees, status, availability }`, the same shape `pullRequestFor`
/// answers. Rows whose worktree is in `worktrees` show `status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "pull-request-changed")]
pub struct PullRequestChangedEvent {
    pub repo: String,
    pub branch: String,
    pub worktrees: Vec<String>,
    pub status: Option<PullRequestStatusView>,
    pub availability: HostAvailabilityView,
}

impl From<&PullRequestChanged> for PullRequestChangedEvent {
    fn from(event: &PullRequestChanged) -> Self {
        let view = PullRequestView::from(&event.pull_request);
        Self {
            repo: view.repo,
            branch: view.branch,
            worktrees: view.worktrees,
            status: view.status,
            availability: view.availability,
        }
    }
}
