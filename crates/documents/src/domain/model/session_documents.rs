use std::path::Path;

use projects::ProjectId;
use sessions::SessionId;
use shared::Timestamp;

use crate::domain::model::document::Document;
use crate::domain::types::found_document::FoundDocument;
use crate::domain::types::recording::Recording;

/// The documents of one session, its subagents' included, the most recent first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionDocuments {
    session_id: SessionId,
    project_id: ProjectId,
    documents: Vec<Document>,
}

impl SessionDocuments {
    /// The most a session keeps: past it the oldest one goes.
    pub const MAX: usize = 200;

    /// `documents`, the most recent first.
    pub fn new(session_id: SessionId, project_id: ProjectId, documents: Vec<Document>) -> Self {
        Self {
            session_id,
            project_id,
            documents,
        }
    }

    /// Records `found` as the most recent document. A file it has already is not listed twice: it
    /// comes back on top, unless the user only pointed at it (`Unchanged`: nothing happened to
    /// it).
    pub fn record(&mut self, found: FoundDocument, at: Timestamp) -> Recording {
        let known = self
            .documents
            .iter()
            .position(|document| document.path() == found.path);
        let Some(position) = known else {
            self.documents.insert(0, Document::new(found, at));
            self.documents.truncate(Self::MAX);
            return Recording::New;
        };
        if !found.origin.is_from_an_agent() {
            return Recording::Unchanged;
        }
        let mut document = self.documents.remove(position);
        document.seen_again(found.origin, at);
        self.documents.insert(0, document);
        Recording::Again
    }

    /// The one of `documents` recorded at exactly `path`.
    pub fn find_in<'a>(documents: &'a [Document], path: &Path) -> Option<&'a Document> {
        documents.iter().find(|document| document.path() == path)
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    /// The most recent first.
    pub fn documents(&self) -> &[Document] {
        &self.documents
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::document_kind::DocumentKind;
    use crate::domain::types::document_origin::DocumentOrigin;

    fn none() -> SessionDocuments {
        SessionDocuments::new(SessionId::new(), ProjectId::new(), Vec::new())
    }

    fn found(path: &str, origin: DocumentOrigin) -> FoundDocument {
        FoundDocument {
            path: path.into(),
            kind: DocumentKind::Image,
            origin,
        }
    }

    fn at(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis)
    }

    fn paths(documents: &SessionDocuments) -> Vec<&str> {
        documents
            .documents()
            .iter()
            .filter_map(|document| document.path().to_str())
            .collect()
    }

    #[test]
    fn a_document_is_listed_once_the_most_recent_first() {
        let mut documents = none();
        assert_eq!(
            documents.record(found("/a.png", DocumentOrigin::Named), at(1)),
            Recording::New
        );
        documents.record(found("/b.png", DocumentOrigin::Named), at(2));

        assert_eq!(
            documents.record(found("/a.png", DocumentOrigin::Written), at(3)),
            Recording::Again
        );

        assert_eq!(paths(&documents), ["/a.png", "/b.png"]);
        let first = &documents.documents()[0];
        assert_eq!((first.first_at(), first.last_at()), (at(1), at(3)));
        assert_eq!(first.origin(), DocumentOrigin::Written);
    }

    #[test]
    fn a_written_document_an_answer_names_is_still_a_written_one() {
        let mut documents = none();
        documents.record(found("/a.png", DocumentOrigin::Written), at(1));
        documents.record(found("/a.png", DocumentOrigin::Named), at(2));
        assert_eq!(documents.documents()[0].origin(), DocumentOrigin::Written);
    }

    #[test]
    fn pointing_at_a_document_it_has_changes_nothing() {
        let mut documents = none();
        documents.record(found("/a.png", DocumentOrigin::Written), at(1));
        documents.record(found("/b.png", DocumentOrigin::Written), at(2));
        let before = documents.clone();

        assert_eq!(
            documents.record(found("/a.png", DocumentOrigin::Printed), at(3)),
            Recording::Unchanged
        );
        assert_eq!(documents, before);
    }

    #[test]
    fn past_the_most_it_keeps_the_oldest_goes() {
        let mut documents = none();
        for index in 0..=SessionDocuments::MAX {
            documents.record(
                found(&format!("/{index}.png"), DocumentOrigin::Named),
                at(1),
            );
        }
        assert_eq!(documents.documents().len(), SessionDocuments::MAX);
        assert_eq!(
            SessionDocuments::find_in(documents.documents(), Path::new("/0.png")),
            None
        );
        assert!(SessionDocuments::find_in(documents.documents(), Path::new("/1.png")).is_some());
    }
}
