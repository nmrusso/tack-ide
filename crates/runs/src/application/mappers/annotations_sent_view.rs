use serde::Serialize;

use crate::application::mappers::message_delivery_view::MessageDeliveryView;

/// Annotations typed into the session's prompt: how, and the message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AnnotationsSentView {
    pub delivery: MessageDeliveryView,
    pub message: String,
}
