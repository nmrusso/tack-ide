use serde::Serialize;

use crate::application::mappers::quoted_text_warnings_view::QuotedTextWarningsView;
use crate::application::mappers::review_target_view::ReviewTargetView;
use crate::domain::types::composed_review::ComposedReview;

/// The review as it would be sent now: its message, who it is about and how many comments it
/// carries (every unsent one of its context, outdated ones included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReviewPreviewView {
    /// Exactly what is sent. Send it back as `sendReview`'s `previewedMessage`.
    pub message: String,
    pub target: ReviewTargetView,
    pub comment_count: u32,
    /// What the quoted text holds that the user should know of before sending it.
    pub warnings: QuotedTextWarningsView,
}

impl From<&ComposedReview> for ReviewPreviewView {
    fn from(review: &ComposedReview) -> Self {
        Self {
            message: review.message.clone(),
            target: (&review.target).into(),
            comment_count: u32::try_from(review.comments.len()).unwrap_or(u32::MAX),
            warnings: (&review.warnings).into(),
        }
    }
}
