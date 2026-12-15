use crate::application::mappers::restorable_session_view::RestorableSessionView;
use crate::application::queries::list_restorable_sessions_query::ListRestorableSessionsQuery;
use crate::application::services::restore_check::RestoreCheck;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::model::session::Session;

/// The sessions the previous run left open and that wait to be restored or discarded, in tab
/// order, each with its project and whether it can be restored (and why not).
///
/// Asks the filesystem whether each project folder still exists (cheap, local).
#[derive(Clone)]
pub struct ListRestorableSessionsHandler {
    changes: SessionChanges,
    check: RestoreCheck,
}

impl ListRestorableSessionsHandler {
    pub(crate) fn new(changes: SessionChanges, check: RestoreCheck) -> Self {
        Self { changes, check }
    }

    pub fn handle(&self, _query: ListRestorableSessionsQuery) -> Vec<RestorableSessionView> {
        self.changes
            .open_sessions()
            .iter()
            .filter(|session| session.is_awaiting_restore())
            .map(|session: &Session| {
                let (project, blocker) = self.check.check(session);
                RestorableSessionView::new(session, &project, blocker)
            })
            .collect()
    }
}
