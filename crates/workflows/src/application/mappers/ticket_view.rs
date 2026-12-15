use serde::Serialize;

use crate::domain::model::ticket_ref::TicketRef;

/// The ticket of a branch, with its link when the profile has one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TicketView {
    pub id: String,
    pub url: Option<String>,
}

impl From<TicketRef> for TicketView {
    fn from(ticket: TicketRef) -> Self {
        Self {
            id: ticket.id,
            url: ticket.url,
        }
    }
}
