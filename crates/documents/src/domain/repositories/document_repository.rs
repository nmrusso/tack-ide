use projects::ProjectId;
use sessions::SessionId;

use crate::domain::model::document::Document;
use crate::domain::model::session_documents::SessionDocuments;
use crate::domain::types::document_error::DocumentError;

/// Port: where the documents of the sessions live, across restarts. A change that cannot be
/// persisted changes nothing and fails with `StorageReadOnly` (the database only accepts reads)
/// or `Storage`.
pub(crate) trait DocumentRepository: Send + Sync {
    /// The documents of a session, the most recent first; none for one without any.
    fn of_session(&self, session_id: SessionId) -> Result<Vec<Document>, DocumentError>;
    /// Replaces the documents of a session with these, all or none.
    fn save(&self, documents: &SessionDocuments) -> Result<(), DocumentError>;
    /// Drops every document of a session; one without any is not an error.
    fn forget(&self, session_id: SessionId) -> Result<(), DocumentError>;
    /// Every session with documents, and its project.
    fn sessions(&self) -> Result<Vec<(SessionId, ProjectId)>, DocumentError>;
}
