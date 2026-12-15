use serde::Serialize;

use crate::domain::types::message_delivery::MessageDelivery;

/// How the session's CLI took the annotations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum MessageDeliveryView {
    /// Typed into its prompt (not submitted).
    Delivered,
    /// Its agent is working: the CLI queued the paste.
    Queued,
}

impl From<MessageDelivery> for MessageDeliveryView {
    fn from(delivery: MessageDelivery) -> Self {
        match delivery {
            MessageDelivery::Delivered => Self::Delivered,
            MessageDelivery::Queued => Self::Queued,
        }
    }
}
