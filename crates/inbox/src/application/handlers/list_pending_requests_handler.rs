use crate::application::mappers::pending_request_view::PendingRequestView;
use crate::application::queries::list_pending_requests_query::ListPendingRequestsQuery;
use crate::application::services::pending_requests::PendingRequests;

/// Every pending request of every session, oldest first.
#[derive(Clone)]
pub struct ListPendingRequestsHandler {
    requests: PendingRequests,
}

impl ListPendingRequestsHandler {
    pub(crate) fn new(requests: PendingRequests) -> Self {
        Self { requests }
    }

    pub fn handle(&self, _query: ListPendingRequestsQuery) -> Vec<PendingRequestView> {
        self.requests
            .all()
            .iter()
            .map(PendingRequestView::from)
            .collect()
    }
}
