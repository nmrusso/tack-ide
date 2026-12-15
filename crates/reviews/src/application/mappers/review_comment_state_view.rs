use serde::Serialize;

use crate::domain::types::review_comment_state::ReviewCommentState;

/// Where a review comment is, for the UI: `draft`, `outdated` (its lines changed; still
/// sendable, quoting them as they were) or `sent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ReviewCommentStateView {
    Draft,
    Outdated,
    Sent,
}

impl From<ReviewCommentState> for ReviewCommentStateView {
    fn from(state: ReviewCommentState) -> Self {
        match state {
            ReviewCommentState::Draft => Self::Draft,
            ReviewCommentState::Outdated => Self::Outdated,
            ReviewCommentState::Sent { .. } => Self::Sent,
        }
    }
}
