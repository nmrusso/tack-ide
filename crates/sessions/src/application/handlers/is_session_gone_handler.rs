use std::sync::Arc;

use crate::application::queries::is_session_gone_query::IsSessionGoneQuery;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::repositories::session_set_repository::SessionSetRepository;

/// Whether a session is known to be closed and in no saved set of its project. `false` whenever
/// that cannot be told (its row, a set's or the whole database could not be read): what is kept
/// of a session is dropped only on a `true`.
///
/// Blocking (the database).
#[derive(Clone)]
pub struct IsSessionGoneHandler {
    changes: SessionChanges,
    sets: Arc<dyn SessionSetRepository>,
}

impl IsSessionGoneHandler {
    pub(crate) fn new(changes: SessionChanges, sets: Arc<dyn SessionSetRepository>) -> Self {
        Self { changes, sets }
    }

    pub fn handle(&self, query: IsSessionGoneQuery) -> bool {
        let is_closed = || self.changes.is_known_closed(query.session_id);
        // Twice: a session saved for later closes after its set is saved, one restored opens
        // before its set is deleted. Looked at once, either could be seen in neither place.
        is_closed() && !self.sets.may_hold(query.project_id, query.session_id) && is_closed()
    }
}
