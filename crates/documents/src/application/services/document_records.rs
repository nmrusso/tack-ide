use std::path::Path;
use std::sync::{Arc, Mutex};

use projects::ProjectId;
use sessions::SessionId;
use shared::{EventBus, MutexExt, Timestamp};

use crate::application::ports::document_files::DocumentFiles;
use crate::domain::events::documents_changed::DocumentsChanged;
use crate::domain::model::document::Document;
use crate::domain::model::session_documents::SessionDocuments;
use crate::domain::repositories::document_repository::DocumentRepository;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::found_document::FoundDocument;

/// The documents of every session: records new ones and says which file a session may touch. The
/// one place that writes them, one change at a time, each published as `DocumentsChanged`.
#[derive(Clone)]
pub(crate) struct DocumentRecords {
    documents: Arc<dyn DocumentRepository>,
    files: Arc<dyn DocumentFiles>,
    events: Arc<dyn EventBus<DocumentsChanged>>,
    changing: Arc<Mutex<()>>,
}

impl DocumentRecords {
    pub(crate) fn new(
        documents: Arc<dyn DocumentRepository>,
        files: Arc<dyn DocumentFiles>,
        events: Arc<dyn EventBus<DocumentsChanged>>,
    ) -> Self {
        Self {
            documents,
            files,
            events,
            changing: Arc::default(),
        }
    }

    /// The documents of a session, the most recent first.
    pub(crate) fn of_session(&self, session_id: SessionId) -> Result<Vec<Document>, DocumentError> {
        self.documents.of_session(session_id)
    }

    /// It is no longer at the path it was recorded at.
    pub(crate) fn is_missing(&self, document: &Document) -> bool {
        self.files.ensure_unmoved(document.path()).is_err()
    }

    /// Records `found` in a session, the first one on top. Saved and published once, only when
    /// something changed.
    pub(crate) fn record(
        &self,
        session_id: SessionId,
        project_id: ProjectId,
        found: Vec<FoundDocument>,
        at: Timestamp,
    ) -> Result<(), DocumentError> {
        if found.is_empty() {
            return Ok(());
        }
        let _changing = self.changing.lock_unpoisoned();
        let mut documents = SessionDocuments::new(
            session_id,
            project_id,
            self.documents.of_session(session_id)?,
        );
        let mut added = Vec::new();
        let mut changed = false;
        // The first one last, so it ends on top.
        for document in found.into_iter().rev() {
            let (path, origin) = (document.path.clone(), document.origin);
            let recording = documents.record(document, at);
            changed |= recording.changed_something();
            if recording.is_new() && origin.is_from_an_agent() {
                added.insert(0, path);
            }
        }
        if changed {
            self.documents.save(&documents)?;
            self.events.publish(DocumentsChanged { session_id, added });
        }
        Ok(())
    }

    /// What is on disk changed for a document the session has: list them again.
    pub(crate) fn publish_a_change(&self, session_id: SessionId) {
        self.events.publish(DocumentsChanged {
            session_id,
            added: Vec::new(),
        });
    }

    /// The file a session may read, open or show: one recorded at exactly `path`, still the
    /// regular file it was. Everything that touches a file outside a project goes through here.
    pub(crate) fn allowed(
        &self,
        session_id: SessionId,
        path: &str,
    ) -> Result<Document, DocumentError> {
        let recorded =
            SessionDocuments::find_in(&self.documents.of_session(session_id)?, Path::new(path))
                .cloned()
                .ok_or_else(|| DocumentError::NotRecorded(path.to_owned()))?;
        self.files.ensure_unmoved(recorded.path())?;
        Ok(recorded)
    }

    /// Drops the documents of every session `is_kept` says no to.
    pub(crate) fn forget_all_but(
        &self,
        is_kept: impl Fn(SessionId, ProjectId) -> bool,
    ) -> Result<(), DocumentError> {
        for (session_id, project_id) in self.documents.sessions()? {
            if is_kept(session_id, project_id) {
                continue;
            }
            {
                let _changing = self.changing.lock_unpoisoned();
                self.documents.forget(session_id)?;
            }
            tracing::debug!(%session_id, "the documents of a session that is gone were dropped");
            self.publish_a_change(session_id);
        }
        Ok(())
    }
}
