use shared::SessionId;

use crate::domain::model::pending_request::PendingRequest;
use crate::domain::model::pending_request_id::PendingRequestId;

/// A session's pending requests changed (one arrived, was answered or settled): all of them
/// now, oldest first, and the one that arrived when that is what changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRequestsChanged {
    pub session_id: SessionId,
    pub requests: Vec<PendingRequest>,
    pub arrived: Option<PendingRequestId>,
}

impl PendingRequestsChanged {
    /// The request of a subagent that just arrived, if that is what changed.
    pub fn arrived_from_subagent(&self) -> Option<&PendingRequestId> {
        let arrived = self.arrived.as_ref()?;
        self.requests
            .iter()
            .find(|request| request.id() == arrived && !request.is_from_main_agent())
            .map(PendingRequest::id)
    }
}
