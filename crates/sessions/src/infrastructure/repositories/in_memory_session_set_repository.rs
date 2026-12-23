use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use shared::{MutexExt, SessionId};

use projects::ProjectId;

use crate::domain::model::session_set::{SessionSet, SessionSetId};
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;

/// Session sets in memory: they only live as long as the app (the application tests use it; the
/// app persists them with `SqliteSessionSetRepository`).
#[derive(Default)]
pub(crate) struct InMemorySessionSetRepository {
    sets: Mutex<HashMap<SessionSetId, SessionSet>>,
}

impl InMemorySessionSetRepository {
    fn sets(&self) -> MutexGuard<'_, HashMap<SessionSetId, SessionSet>> {
        // The map stays consistent even if a holder panicked: every update is a single call.
        self.sets.lock_unpoisoned()
    }
}

impl SessionSetRepository for InMemorySessionSetRepository {
    fn save(&self, set: SessionSet) -> Result<(), SessionError> {
        self.sets().insert(set.id(), set);
        Ok(())
    }

    fn get(&self, id: SessionSetId) -> Result<Option<SessionSet>, SessionError> {
        Ok(self.sets().get(&id).cloned())
    }

    fn of_project(&self, project_id: ProjectId) -> Result<Vec<SessionSet>, SessionError> {
        Ok(self
            .sets()
            .values()
            .filter(|set| set.belongs_to(project_id))
            .cloned()
            .collect())
    }

    fn may_hold(&self, project_id: ProjectId, session_id: SessionId) -> bool {
        self.sets()
            .values()
            .any(|set| set.belongs_to(project_id) && set.holds(session_id))
    }

    fn delete(&self, id: SessionSetId) -> Result<(), SessionError> {
        self.sets().remove(&id);
        Ok(())
    }
}
