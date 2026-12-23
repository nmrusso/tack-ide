use std::collections::HashMap;
use std::sync::Mutex;

use projects::ProjectId;
use sessions::SessionId;
use shared::MutexExt;

use crate::domain::model::document::Document;
use crate::domain::model::session_documents::SessionDocuments;
use crate::domain::repositories::document_repository::DocumentRepository;
use crate::domain::types::document_error::DocumentError;

/// Documents in memory only (the application tests); never fails.
#[derive(Default)]
pub(crate) struct InMemoryDocumentRepository {
    sessions: Mutex<HashMap<SessionId, SessionDocuments>>,
}

impl DocumentRepository for InMemoryDocumentRepository {
    fn of_session(&self, session_id: SessionId) -> Result<Vec<Document>, DocumentError> {
        Ok(self
            .sessions
            .lock_unpoisoned()
            .get(&session_id)
            .map(|documents| documents.documents().to_vec())
            .unwrap_or_default())
    }

    fn save(&self, documents: &SessionDocuments) -> Result<(), DocumentError> {
        self.sessions
            .lock_unpoisoned()
            .insert(documents.session_id(), documents.clone());
        Ok(())
    }

    fn forget(&self, session_id: SessionId) -> Result<(), DocumentError> {
        self.sessions.lock_unpoisoned().remove(&session_id);
        Ok(())
    }

    fn sessions(&self) -> Result<Vec<(SessionId, ProjectId)>, DocumentError> {
        Ok(self
            .sessions
            .lock_unpoisoned()
            .values()
            .map(|documents| (documents.session_id(), documents.project_id()))
            .collect())
    }
}
