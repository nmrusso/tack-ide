use std::collections::HashMap;
use std::sync::Mutex;

use shared::{MutexExt, SessionId};

use crate::domain::model::session_agents::SessionAgents;
use crate::domain::repositories::session_agents_repository::SessionAgentsRepository;

/// Subagents in memory: they matter only while their sessions run in this app.
#[derive(Default)]
pub(crate) struct InMemorySessionAgentsRepository {
    /// Every update is a single call, so the map stays consistent even after a panic.
    sessions: Mutex<HashMap<SessionId, SessionAgents>>,
}

impl SessionAgentsRepository for InMemorySessionAgentsRepository {
    fn get(&self, session_id: SessionId) -> Option<SessionAgents> {
        self.sessions.lock_unpoisoned().get(&session_id).cloned()
    }

    fn save(&self, agents: SessionAgents) {
        self.sessions
            .lock_unpoisoned()
            .insert(agents.session_id(), agents);
    }

    fn all(&self) -> Vec<SessionAgents> {
        self.sessions.lock_unpoisoned().values().cloned().collect()
    }

    fn remove(&self, session_id: SessionId) {
        self.sessions.lock_unpoisoned().remove(&session_id);
    }
}
