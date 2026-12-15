use std::sync::{Arc, Mutex};

use providers::{HookDecisions, PermissionDecision};
use shared::{Clock, EventBus, MutexExt, SessionId, Timestamp};

use crate::application::ports::subagent_waits::SubagentWaits;
use crate::domain::events::pending_requests_changed::PendingRequestsChanged;
use crate::domain::model::pending_request::PendingRequest;
use crate::domain::model::pending_request_id::PendingRequestId;
use crate::domain::model::session_requests::SessionRequests;
use crate::domain::repositories::session_requests_repository::SessionRequestsRepository;
use crate::domain::types::inbox_error::InboxError;
use crate::domain::types::requests_change::RequestsChange;

/// What every handler that reads or changes pending requests shares: the repository, the clock,
/// the event bus, the hooks' decisions and one lock, held while a session's requests are loaded,
/// changed, saved and their change published, so hooks and answers never overwrite each other
/// and changes leave in order: which subagents wait (`SubagentWaits`), then the event.
#[derive(Clone)]
pub(crate) struct PendingRequests {
    repository: Arc<dyn SessionRequestsRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventBus<PendingRequestsChanged>>,
    decisions: Arc<dyn HookDecisions>,
    waits: Arc<dyn SubagentWaits>,
    lock: Arc<Mutex<()>>,
}

impl PendingRequests {
    pub(crate) fn new(
        repository: Arc<dyn SessionRequestsRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventBus<PendingRequestsChanged>>,
        decisions: Arc<dyn HookDecisions>,
        waits: Arc<dyn SubagentWaits>,
    ) -> Self {
        Self {
            repository,
            clock,
            events,
            decisions,
            waits,
            lock: Arc::new(Mutex::new(())),
        }
    }

    pub(crate) fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// Runs `change` (a `SessionRequests` mutator) on the requests of `session_id` (empty ones
    /// when it has none), saves them and, when it says its pending requests changed, publishes
    /// `PendingRequestsChanged`.
    pub(crate) fn update<T: RequestsChange>(
        &self,
        session_id: SessionId,
        change: impl FnOnce(&mut SessionRequests) -> T,
    ) -> T {
        let _guard = self.lock.lock_unpoisoned();
        let mut requests = self
            .repository
            .get(session_id)
            .unwrap_or_else(|| SessionRequests::new(session_id));
        let known: Vec<PendingRequestId> = requests
            .requests()
            .iter()
            .map(|request| request.id().clone())
            .collect();
        let result = change(&mut requests);
        let changed = result
            .changed_requests()
            .then(|| (requests.requests().to_vec(), requests.waiting_subagents()));
        if requests.is_empty() {
            self.repository.remove(session_id);
        } else {
            self.repository.save(requests);
        }
        if let Some((requests, waiting)) = changed {
            self.waits.set_waiting(session_id, waiting);
            let arrived = requests
                .iter()
                .map(PendingRequest::id)
                .find(|id| !known.contains(id))
                .cloned();
            self.events.publish(PendingRequestsChanged {
                session_id,
                requests,
                arrived,
            });
        }
        result
    }

    /// Request `id` of `session_id`, while it is pending.
    pub(crate) fn find(
        &self,
        session_id: SessionId,
        id: &PendingRequestId,
    ) -> Option<PendingRequest> {
        self.repository
            .get(session_id)?
            .requests()
            .iter()
            .find(|request| request.id() == id)
            .cloned()
    }

    /// Every pending request, oldest first.
    pub(crate) fn all(&self) -> Vec<PendingRequest> {
        let mut all: Vec<PendingRequest> = self
            .repository
            .all()
            .iter()
            .flat_map(|session| session.requests().to_vec())
            .collect();
        all.sort_by_key(PendingRequest::received_at);
        all
    }

    /// Sends `decision` to the hook of `request`.
    pub(crate) fn send(
        &self,
        request: &PendingRequest,
        decision: &PermissionDecision,
    ) -> Result<(), InboxError> {
        let gone = |cause| InboxError::RequestGone {
            request: request.id().clone(),
            cause,
        };
        let hook = request.hook().ok_or_else(|| gone(None))?;
        self.decisions
            .send(hook, Some(decision))
            .map_err(|cause| gone(Some(cause)))
    }

    /// Lets the hooks of `requests` go without a decision (they exit; the CLI's prompt stays).
    pub(crate) fn release(&self, requests: &[PendingRequest]) {
        for hook in requests.iter().filter_map(PendingRequest::hook) {
            if let Err(error) = self.decisions.send(hook, None) {
                tracing::debug!(
                    error = %shared::error_chain(&error),
                    %hook,
                    "a settled request's hook was already gone"
                );
            }
        }
    }
}
