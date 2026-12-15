use std::sync::Arc;

use crate::application::mappers::location_source_view::LocationSourceView;
use crate::application::mappers::session_location_view::SessionLocationView;
use crate::application::ports::branch_lookup::BranchLookup;
use crate::application::queries::session_location_query::SessionLocationQuery;
use crate::application::services::session_changes::SessionChanges;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Where a session's agent works now (`Session::current_cwd`), the branch checked out there and
/// what placed it there, since when. Fails with `SessionNotFound` for a session the app does not know.
///
/// Blocking (asks git): entry points run it on a blocking thread, which is why it is `Clone`.
#[derive(Clone)]
pub struct SessionLocationHandler {
    changes: SessionChanges,
    branches: Arc<dyn BranchLookup>,
}

impl SessionLocationHandler {
    pub(crate) fn new(changes: SessionChanges, branches: Arc<dyn BranchLookup>) -> Self {
        Self { changes, branches }
    }

    pub fn handle(&self, query: SessionLocationQuery) -> Result<SessionLocationView, SessionError> {
        let id = session_id(&query.session_id)?;
        // The lock is not held while git runs.
        let (cwd, source, since) = {
            let _reading = self.changes.lock();
            let session = self.changes.find(id)?;
            (
                session.current_cwd().to_path_buf(),
                LocationSourceView::from(session.location_source()),
                session.located_at().as_ui_millis(),
            )
        };
        Ok(SessionLocationView {
            branch: self.branches.current_branch(&cwd),
            cwd: cwd.display().to_string(),
            source,
            since,
        })
    }
}
