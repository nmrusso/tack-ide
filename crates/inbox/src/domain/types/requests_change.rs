use providers::PermissionDecision;

use crate::domain::model::pending_request::PendingRequest;
use crate::domain::types::request_reception::RequestReception;

/// What a change of a session's requests (a `SessionRequests` mutator) gives back, which says
/// whether its pending requests changed: only a change is published.
pub trait RequestsChange {
    fn changed_requests(&self) -> bool;
}

/// A mutator answering `bool` answers whether it changed them.
impl RequestsChange for bool {
    fn changed_requests(&self) -> bool {
        *self
    }
}

impl RequestsChange for RequestReception {
    fn changed_requests(&self) -> bool {
        self.is_taken()
    }
}

/// The requests a mutator removed.
impl RequestsChange for Vec<PendingRequest> {
    fn changed_requests(&self) -> bool {
        !self.is_empty()
    }
}

/// An answered request, gone from the pending ones.
impl RequestsChange for (PendingRequest, PermissionDecision) {
    fn changed_requests(&self) -> bool {
        true
    }
}

/// A refused change changed nothing.
impl<T: RequestsChange, E> RequestsChange for Result<T, E> {
    fn changed_requests(&self) -> bool {
        self.as_ref().is_ok_and(RequestsChange::changed_requests)
    }
}
