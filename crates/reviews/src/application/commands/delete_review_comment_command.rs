use serde::Deserialize;

/// Remove a review comment (sent or not).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteReviewCommentCommand {
    pub comment_id: String,
}
