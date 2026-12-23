use projects::ProjectId;
use sessions::SessionId;
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::document::Document;
use crate::domain::model::session_documents::SessionDocuments;
use crate::domain::repositories::document_repository::DocumentRepository;
use crate::domain::types::document_error::DocumentError;
use crate::infrastructure::mappers::document_row::{DocumentRow, session_of};

/// Documents in the `session_documents` table, read on demand (a session has a few hundred at
/// most). Rows that cannot be read (written by a newer app) are skipped.
///
/// When the database only accepts reads (newer than the app, or a failed startup) changes fail
/// with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteDocumentRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

impl SqliteDocumentRepository {
    /// Blocking (asks the database whether it takes writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }
}

/// `error` classified, logged unless the database only accepts reads.
fn failed(error: sqlx::Error) -> StorageFailure {
    classify(&error).logged("session documents storage failed")
}

impl From<StorageFailure> for DocumentError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(failure.to_string()),
        }
    }
}

const DELETE: &str = "DELETE FROM session_documents WHERE session_id = ?";

/// The documents of session `id` become `rows`, inserted in that order.
async fn replace(pool: &SqlitePool, id: String, rows: Vec<DocumentRow>) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    sqlx::query(DELETE)
        .bind(id)
        .execute(&mut *transaction)
        .await?;
    for row in rows {
        sqlx::query(
            "INSERT INTO session_documents (project_id, session_id, path, kind, origin, first_at,
                                            last_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(row.project_id)
        .bind(row.session_id)
        .bind(row.path)
        .bind(row.kind)
        .bind(row.origin)
        .bind(row.first_at)
        .bind(row.last_at)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await
}

impl DocumentRepository for SqliteDocumentRepository {
    fn of_session(&self, session_id: SessionId) -> Result<Vec<Document>, DocumentError> {
        let pool = self.pool.clone();
        let rows = block_on_storage(async move {
            sqlx::query(
                "SELECT project_id, session_id, path, kind, origin, first_at, last_at
                 FROM session_documents WHERE session_id = ? ORDER BY rowid DESC",
            )
            .bind(session_id.to_string())
            .fetch_all(&pool)
            .await
        })
        .map_err(failed)?;
        let mut documents = Vec::with_capacity(rows.len());
        for row in &rows {
            match DocumentRow::read(row).map_err(failed)?.into_document() {
                Ok(document) => documents.push(document),
                Err(reason) => {
                    tracing::warn!(%session_id, %reason, "skipping an unreadable document row");
                }
            }
        }
        Ok(documents)
    }

    fn save(&self, documents: &SessionDocuments) -> Result<(), DocumentError> {
        self.gate.ensure()?;
        let id = documents.session_id().to_string();
        let rows = DocumentRow::all_of(documents);
        let pool = self.pool.clone();
        block_on_storage(async move { replace(&pool, id, rows).await })
            .map_err(|error| failed(error).into())
    }

    fn forget(&self, session_id: SessionId) -> Result<(), DocumentError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        block_on_storage(async move {
            sqlx::query(DELETE)
                .bind(session_id.to_string())
                .execute(&pool)
                .await
        })
        .map(|_| ())
        .map_err(|error| failed(error).into())
    }

    fn sessions(&self) -> Result<Vec<(SessionId, ProjectId)>, DocumentError> {
        let pool = self.pool.clone();
        let rows = block_on_storage(async move {
            sqlx::query("SELECT DISTINCT session_id, project_id FROM session_documents")
                .fetch_all(&pool)
                .await
        })
        .map_err(failed)?;
        Ok(rows
            .iter()
            .filter_map(|row| {
                session_of(row)
                    .inspect_err(|reason| {
                        tracing::warn!(%reason, "skipping the documents of an unreadable session");
                    })
                    .ok()
            })
            .collect())
    }
}
