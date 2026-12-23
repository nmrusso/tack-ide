use std::path::Path;
use std::sync::Arc;

use shared::Clock;

use crate::application::commands::record_printed_path_command::RecordPrintedPathCommand;
use crate::application::mappers::document_view::DocumentView;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::services::document_records::DocumentRecords;
use crate::application::services::file_finder::FileFinder;
use crate::application::validations::ids::session_id;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_origin::DocumentOrigin;
use crate::domain::types::found_document::FoundDocument;

/// Records the path the user clicked in the terminal of a session and answers what it is. Any
/// regular file: the user pointed at it. One the session had already stays as it was.
///
/// Blocking (the disk and the database).
#[derive(Clone)]
pub struct RecordPrintedPathHandler {
    records: DocumentRecords,
    sessions: Arc<dyn DocumentSessions>,
    finder: FileFinder,
    clock: Arc<dyn Clock>,
}

impl RecordPrintedPathHandler {
    pub(crate) fn new(
        records: DocumentRecords,
        sessions: Arc<dyn DocumentSessions>,
        finder: FileFinder,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            records,
            sessions,
            finder,
            clock,
        }
    }

    pub fn handle(
        &self,
        command: &RecordPrintedPathCommand,
    ) -> Result<DocumentView, DocumentError> {
        let id = session_id(&command.session_id)?;
        let session = self
            .sessions
            .find(id)
            .ok_or_else(|| DocumentError::SessionNotFound(id.to_string()))?;
        let (path, kind) = self.finder.clicked(&command.path, &session.folders)?;
        let found = FoundDocument {
            path: path.clone(),
            kind,
            origin: DocumentOrigin::Printed,
        };
        self.records
            .record(id, session.project_id, vec![found], self.clock.now())?;
        let recorded = self.records.allowed(id, &shown(&path))?;
        Ok(DocumentView::new(&recorded, false))
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}
