use crate::application::mappers::session_view::SessionView;
use crate::application::queries::list_open_sessions_query::ListOpenSessionsQuery;
use crate::application::services::session_changes::SessionChanges;

/// The open sessions, in tab order.
#[derive(Clone)]
pub struct ListOpenSessionsHandler {
    changes: SessionChanges,
}

impl ListOpenSessionsHandler {
    pub(crate) fn new(changes: SessionChanges) -> Self {
        Self { changes }
    }

    pub fn handle(&self, _query: ListOpenSessionsQuery) -> Vec<SessionView> {
        self.changes
            .open_sessions()
            .iter()
            .map(SessionView::from)
            .collect()
    }
}
