use std::sync::Arc;

use crate::application::commands::forget_gone_sessions_command::ForgetGoneSessionsCommand;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::services::document_records::DocumentRecords;
use crate::domain::types::document_error::DocumentError;

/// Drops the documents of the sessions that are really gone. A closed one in a saved set is not:
/// restored, it keeps its id and its documents. Nor is one that could not be loaded: only what is
/// known to be gone is dropped.
///
/// Blocking (the database).
#[derive(Clone)]
pub struct ForgetGoneSessionsHandler {
    records: DocumentRecords,
    sessions: Arc<dyn DocumentSessions>,
}

impl ForgetGoneSessionsHandler {
    pub(crate) fn new(records: DocumentRecords, sessions: Arc<dyn DocumentSessions>) -> Self {
        Self { records, sessions }
    }

    pub fn handle(&self, _: ForgetGoneSessionsCommand) -> Result<(), DocumentError> {
        self.records
            .forget_all_but(|session_id, project_id| self.sessions.is_kept(session_id, project_id))
    }
}
