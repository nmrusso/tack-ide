use providers::ProviderKind;

use crate::application::queries::find_session_provider_query::FindSessionProviderQuery;
use crate::application::services::session_changes::SessionChanges;

/// The provider an open session runs; `None` for a closed one or one this run does not know.
/// Cheap (a lookup by id).
#[derive(Clone)]
pub struct FindSessionProviderHandler {
    changes: SessionChanges,
}

impl FindSessionProviderHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, query: FindSessionProviderQuery) -> Option<ProviderKind> {
        self.changes
            .find(query.session_id)
            .ok()
            .filter(|session| !session.is_closed())
            .map(|session| session.provider())
    }
}
