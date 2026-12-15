use serde::Serialize;
use sessions::InputDelivery;

/// How the session took a review: `delivered` (it starts the agent's next turn now) or
/// `queued` (its agent was working; its CLI runs it when the turn ends).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum InputDeliveryView {
    Delivered,
    Queued,
}

impl From<InputDelivery> for InputDeliveryView {
    fn from(delivery: InputDelivery) -> Self {
        match delivery {
            InputDelivery::Delivered => Self::Delivered,
            InputDelivery::Queued => Self::Queued,
        }
    }
}
