use crate::application::mappers::document_view::DocumentView;
use crate::application::queries::list_documents_query::ListDocumentsQuery;
use crate::application::services::document_records::DocumentRecords;
use crate::application::validations::ids::session_id;
use crate::domain::types::document_error::DocumentError;

/// The documents of a session, the most recent first, each saying whether it is still there.
///
/// Blocking (the database, and the disk once per document).
#[derive(Clone)]
pub struct ListDocumentsHandler {
    records: DocumentRecords,
}

impl ListDocumentsHandler {
    pub(crate) fn new(records: DocumentRecords) -> Self {
        Self { records }
    }

    pub fn handle(&self, query: &ListDocumentsQuery) -> Result<Vec<DocumentView>, DocumentError> {
        let documents = self.records.of_session(session_id(&query.session_id)?)?;
        Ok(documents
            .iter()
            .map(|document| DocumentView::new(document, self.records.is_missing(document)))
            .collect())
    }
}
