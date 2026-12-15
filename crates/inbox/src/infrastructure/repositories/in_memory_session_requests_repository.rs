use std::collections::HashMap;
use std::sync::Mutex;

use shared::{MutexExt, SessionId};

use crate::domain::model::session_requests::SessionRequests;
use crate::domain::repositories::session_requests_repository::SessionRequestsRepository;

/// Pending requests in memory: their hooks wait on this app's connections only.
#[derive(Default)]
pub(crate) struct InMemorySessionRequestsRepository {
    /// Every update is a single call, so the map stays consistent even after a panic.
    sessions: Mutex<HashMap<SessionId, SessionRequests>>,
}

impl SessionRequestsRepository for InMemorySessionRequestsRepository {
    fn get(&self, session_id: SessionId) -> Option<SessionRequests> {
        self.sessions.lock_unpoisoned().get(&session_id).cloned()
    }

    fn save(&self, requests: SessionRequests) {
        self.sessions
            .lock_unpoisoned()
            .insert(requests.session_id(), requests);
    }

    fn all(&self) -> Vec<SessionRequests> {
        self.sessions.lock_unpoisoned().values().cloned().collect()
    }

    fn remove(&self, session_id: SessionId) {
        self.sessions.lock_unpoisoned().remove(&session_id);
    }
}
