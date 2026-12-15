use crate::domain::model::review_comment::ReviewComment;
use crate::domain::types::quoted_text_warnings::QuotedTextWarnings;
use crate::domain::types::review_target::ReviewTarget;

/// A review ready to send: who it is about, the comments it carries and its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposedReview {
    pub target: ReviewTarget,
    pub comments: Vec<ReviewComment>,
    pub message: String,
    /// What the quoted text holds that the user should know of before sending it.
    pub warnings: QuotedTextWarnings,
}

impl ComposedReview {
    /// Whether this is the review whose message the user saw as `previewed`.
    pub fn reads_as(&self, previewed: &str) -> bool {
        self.message == previewed
    }
}
