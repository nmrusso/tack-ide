use serde::Serialize;

use crate::application::mappers::input_delivery_view::InputDeliveryView;
use crate::application::mappers::review_comment_view::ReviewCommentView;
use crate::application::mappers::review_target_view::ReviewTargetView;

/// A review that was sent: how its session took it, when, the message and the comments it
/// carried (now `sent`).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSentView {
    pub delivery: InputDeliveryView,
    pub target: ReviewTargetView,
    /// ms since the Unix epoch.
    pub sent_at: f64,
    pub message: String,
    pub comments: Vec<ReviewCommentView>,
}
