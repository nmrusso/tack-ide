use serde::Deserialize;

/// Every pending request of every session, oldest first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, specta::Type)]
pub struct ListPendingRequestsQuery {}
