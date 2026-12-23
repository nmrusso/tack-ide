use projects::ProjectId;
use sessions::SessionId;
use shared::Timestamp;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

use crate::domain::model::document::Document;
use crate::domain::model::session_documents::SessionDocuments;
use crate::domain::types::document_kind::DocumentKind;
use crate::domain::types::document_origin::DocumentOrigin;
use crate::domain::types::found_document::FoundDocument;

/// A `session_documents` row: `kind` and `origin` by name, timestamps in milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DocumentRow {
    pub(crate) project_id: String,
    pub(crate) session_id: String,
    pub(crate) path: String,
    pub(crate) kind: String,
    pub(crate) origin: String,
    pub(crate) first_at: i64,
    pub(crate) last_at: i64,
}

impl DocumentRow {
    pub(crate) fn read(row: &SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            project_id: row.try_get("project_id")?,
            session_id: row.try_get("session_id")?,
            path: row.try_get("path")?,
            kind: row.try_get("kind")?,
            origin: row.try_get("origin")?,
            first_at: row.try_get("first_at")?,
            last_at: row.try_get("last_at")?,
        })
    }

    /// The rows of a session, its oldest document first: they are read back in the order they
    /// are inserted.
    pub(crate) fn all_of(documents: &SessionDocuments) -> Vec<Self> {
        documents
            .documents()
            .iter()
            .rev()
            .map(|document| Self {
                project_id: documents.project_id().to_string(),
                session_id: documents.session_id().to_string(),
                path: document.path().display().to_string(),
                kind: document.kind().as_str().to_owned(),
                origin: document.origin().as_str().to_owned(),
                first_at: document.first_at().as_millis(),
                last_at: document.last_at().as_millis(),
            })
            .collect()
    }

    /// The document it holds; `Err` with the reason when the row cannot be one (it is skipped).
    pub(crate) fn into_document(self) -> Result<Document, String> {
        let kind =
            DocumentKind::parse(&self.kind).ok_or_else(|| format!("kind `{}`", self.kind))?;
        let origin = DocumentOrigin::parse(&self.origin)
            .ok_or_else(|| format!("origin `{}`", self.origin))?;
        Ok(Document::restored(
            FoundDocument {
                path: self.path.into(),
                kind,
                origin,
            },
            Timestamp::from_millis(self.first_at),
            Timestamp::from_millis(self.last_at),
        ))
    }
}

/// A session with documents and its project, as saved; `Err` with the reason when an id cannot be
/// read.
pub(crate) fn session_of(row: &SqliteRow) -> Result<(SessionId, ProjectId), String> {
    let id = |column: &str| {
        row.try_get::<String, _>(column)
            .map_err(|error| error.to_string())
    };
    Ok((
        SessionId::parse(&id("session_id")?).map_err(|error| error.to_string())?,
        ProjectId::parse(&id("project_id")?).map_err(|error| error.to_string())?,
    ))
}
