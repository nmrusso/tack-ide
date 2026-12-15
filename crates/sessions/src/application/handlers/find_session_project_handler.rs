use projects::ProjectId;

use crate::application::queries::find_session_project_query::FindSessionProjectQuery;
use crate::application::services::session_changes::SessionChanges;

/// The project a session belongs to; `None` for a session this run does not know. Cheap (a
/// lookup by id).
#[derive(Clone)]
pub struct FindSessionProjectHandler {
    changes: SessionChanges,
}

impl FindSessionProjectHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, query: FindSessionProjectQuery) -> Option<ProjectId> {
        self.changes
            .find(query.session_id)
            .ok()
            .map(|session| session.project_id())
    }
}
