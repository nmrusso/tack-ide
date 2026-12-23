use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use shared::MutexExt;

use crate::domain::model::session::Session;
use crate::domain::repositories::session_repository::{SessionChange, SessionRepository};
use crate::domain::types::session_error::SessionError;
use shared::SessionId;

/// Sessions in memory: they only live as long as the app (the application tests use it; the
/// app persists them with `SqliteSessionRepository`).
#[derive(Default)]
pub(crate) struct InMemorySessionRepository {
    sessions: Mutex<HashMap<SessionId, Session>>,
}

impl InMemorySessionRepository {
    fn sessions(&self) -> MutexGuard<'_, HashMap<SessionId, Session>> {
        // The map stays consistent even if a holder panicked: every update is a single call.
        self.sessions.lock_unpoisoned()
    }
}

impl SessionRepository for InMemorySessionRepository {
    fn save(&self, session: Session) -> Result<(), SessionError> {
        self.sessions().insert(session.id(), session);
        Ok(())
    }

    /// Nothing to write: the change is all there is.
    fn update(&self, id: SessionId, change: SessionChange<'_>) -> Result<(), SessionError> {
        let mut sessions = self.sessions();
        let session = sessions
            .get_mut(&id)
            .ok_or(SessionError::SessionNotFound(id))?;
        change(session);
        Ok(())
    }

    fn get(&self, id: SessionId) -> Option<Session> {
        self.sessions().get(&id).cloned()
    }

    fn is_known_closed(&self, id: SessionId) -> bool {
        !self.sessions().get(&id).is_some_and(Session::is_open)
    }

    fn all(&self) -> Vec<Session> {
        self.sessions().values().cloned().collect()
    }

    fn visit(&self, visit: &mut dyn FnMut(&Session)) {
        for session in self.sessions().values() {
            visit(session);
        }
    }
}
