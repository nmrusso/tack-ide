use serde::Serialize;

use crate::domain::types::pull_request_state::PullRequestState;

/// `PullRequestState` for the UI (a draft is `open` with `isDraft`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PullRequestStateView {
    Open,
    Closed,
    Merged,
}

impl From<PullRequestState> for PullRequestStateView {
    fn from(state: PullRequestState) -> Self {
        match state {
            PullRequestState::Open => Self::Open,
            PullRequestState::Closed => Self::Closed,
            PullRequestState::Merged => Self::Merged,
        }
    }
}
