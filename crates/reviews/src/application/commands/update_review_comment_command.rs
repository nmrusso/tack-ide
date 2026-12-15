use serde::Deserialize;

/// Change what an unsent review comment says.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReviewCommentCommand {
    pub comment_id: String,
    pub body: String,
}
