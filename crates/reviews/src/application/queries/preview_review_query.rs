use serde::Deserialize;

/// The message `send_review` would send now for the same fields.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewReviewQuery {
    pub session_id: String,
    pub worktree_path: String,
    pub subagent_id: Option<String>,
    pub note: Option<String>,
}
