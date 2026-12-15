use serde::Serialize;
use shared::Timestamp;

use crate::application::mappers::diff_side_view::DiffSideView;
use crate::application::mappers::review_comment_state_view::ReviewCommentStateView;
use crate::domain::model::review_comment::ReviewComment;

/// A review comment as the UI sees it. Lines are 1-based and inclusive; times are ms since the
/// Unix epoch.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCommentView {
    pub id: String,
    pub project_id: String,
    pub session_id: String,
    /// The subagent whose work it comments; `null`: the session's own.
    pub subagent_id: Option<String>,
    /// The root of the worktree the diff is of.
    pub worktree_path: String,
    /// Relative to the worktree root.
    pub file: String,
    pub side: DiffSideView,
    /// Where its lines are now (they follow edits while it is a draft).
    pub start_line: u32,
    pub end_line: u32,
    /// The commented lines as they were when it was written.
    pub snippet: String,
    pub body: String,
    pub state: ReviewCommentStateView,
    pub created_at: f64,
    pub sent_at: Option<f64>,
}

impl From<&ReviewComment> for ReviewCommentView {
    fn from(comment: &ReviewComment) -> Self {
        Self {
            id: comment.id().to_string(),
            project_id: comment.project_id().to_string(),
            session_id: comment.session_id().to_string(),
            subagent_id: comment.subagent_id().map(ToString::to_string),
            worktree_path: comment.worktree().display().to_string(),
            file: comment.file().to_string(),
            side: comment.side().into(),
            start_line: comment.lines().start(),
            end_line: comment.lines().end(),
            snippet: comment.snippet().to_owned(),
            body: comment.body().to_string(),
            state: comment.state().into(),
            created_at: millis(comment.created_at()),
            sent_at: comment.sent_at().map(millis),
        }
    }
}

/// A timestamp as a plain JS number (ms since the epoch fit exactly in an `f64`).
#[expect(
    clippy::cast_precision_loss,
    reason = "epoch milliseconds stay below 2^53"
)]
pub(crate) fn millis(at: Timestamp) -> f64 {
    at.as_millis() as f64
}
