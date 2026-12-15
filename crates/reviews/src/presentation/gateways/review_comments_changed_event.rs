use serde::{Deserialize, Serialize};

use crate::domain::events::review_comments_changed::ReviewCommentsChanged;

/// `ReviewCommentsChanged` as a typed Tauri event for the UI (`review-comments-changed`): list
/// the comments of `sessionId` on `worktreePath` again.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "review-comments-changed")]
pub struct ReviewCommentsChangedEvent {
    pub session_id: String,
    /// The root of the worktree they comment.
    pub worktree_path: String,
}

impl From<ReviewCommentsChanged> for ReviewCommentsChangedEvent {
    fn from(event: ReviewCommentsChanged) -> Self {
        Self {
            session_id: event.session_id.to_string(),
            worktree_path: event.worktree.display().to_string(),
        }
    }
}
