use std::sync::Arc;

use files::FileContentView;

use crate::application::ports::document_reader::DocumentReader;
use crate::application::queries::read_document_query::ReadDocumentQuery;
use crate::application::services::document_records::DocumentRecords;
use crate::application::validations::ids::session_id;
use crate::domain::types::document_error::DocumentError;

/// The content of a document of a session, wherever it is on this machine: its text, an image as
/// a data URL, or why it is not shown. Refused unless the session has it (`NotRecorded`) and it is
/// still the file it was (`NotFound`, `NotAFile`). Nothing here writes.
///
/// Blocking (reads the file).
#[derive(Clone)]
pub struct ReadDocumentHandler {
    records: DocumentRecords,
    reader: Arc<dyn DocumentReader>,
}

impl ReadDocumentHandler {
    pub(crate) fn new(records: DocumentRecords, reader: Arc<dyn DocumentReader>) -> Self {
        Self { records, reader }
    }

    pub fn handle(&self, query: &ReadDocumentQuery) -> Result<FileContentView, DocumentError> {
        let document = self
            .records
            .allowed(session_id(&query.session_id)?, &query.path)?;
        self.reader.read(document.path())
    }
}
