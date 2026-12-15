use std::path::Path;

use sessions::SessionId;
use storage::{SqlitePool, StorageFailure, WriteGate, block_on_storage, classify};

use crate::domain::model::review_comment::{ReviewComment, ReviewCommentId};
use crate::domain::repositories::review_comment_repository::ReviewCommentRepository;
use crate::domain::types::review_error::ReviewError;
use crate::infrastructure::mappers::review_comment_row::ReviewCommentRow;

/// Review comments in the `review_comments` table, read on demand (a context's comments are
/// few; sent ones pile up over time, so nothing is kept in memory). Rows that cannot be read
/// (written by a newer app) are skipped.
///
/// When the database only accepts reads (newer than the app, or a failed startup) saves fail
/// with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteReviewCommentRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

impl SqliteReviewCommentRepository {
    /// Blocking (asks the database whether it takes writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }

    /// The comments `sql` (one of the `SELECT_*` statements) finds with `binds`.
    fn select(
        &self,
        sql: &'static str,
        binds: &[String],
    ) -> Result<Vec<ReviewComment>, ReviewError> {
        let pool = self.pool.clone();
        let binds = binds.to_vec();
        let rows = block_on_storage(async move {
            let mut query = sqlx::query(sql);
            for value in binds {
                query = query.bind(value);
            }
            query.fetch_all(&pool).await
        })
        .map_err(failed)?;
        let mut comments = Vec::with_capacity(rows.len());
        for row in &rows {
            let row = ReviewCommentRow::read(row).map_err(failed)?;
            let id = row.id.clone();
            match row.into_comment() {
                Ok(comment) => comments.push(comment),
                Err(reason) => {
                    tracing::warn!(comment_id = %id, %reason, "skipping an unreadable review comment row");
                }
            }
        }
        Ok(comments)
    }
}

/// `error` classified, logged unless the database only accepts reads.
fn failed(error: sqlx::Error) -> StorageFailure {
    classify(&error).logged("review comments storage failed")
}

impl From<StorageFailure> for ReviewError {
    fn from(failure: StorageFailure) -> Self {
        match failure {
            StorageFailure::ReadOnly => Self::StorageReadOnly,
            failure => Self::Storage(failure.to_string()),
        }
    }
}

macro_rules! select_comments {
    ($filter:literal) => {
        concat!(
            "SELECT id, project_id, session_id, subagent_id, worktree_path, file, side, ",
            "start_line, end_line, snippet, body, state, created_at, sent_at ",
            "FROM review_comments WHERE ",
            $filter,
            " ORDER BY created_at, id"
        )
    };
}

const SELECT_BY_ID: &str = select_comments!("id = ?");
const SELECT_BY_CONTEXT: &str = select_comments!("session_id = ? AND worktree_path = ?");
const SELECT_UNSENT_IN: &str = select_comments!("worktree_path = ? AND state <> 'sent'");

async fn upsert_all(pool: &SqlitePool, rows: Vec<ReviewCommentRow>) -> Result<(), sqlx::Error> {
    let mut transaction = pool.begin().await?;
    for row in rows {
        sqlx::query(
            "INSERT INTO review_comments (id, project_id, session_id, subagent_id, worktree_path,
                                          file, side, start_line, end_line, snippet, body, state,
                                          created_at, sent_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (id) DO UPDATE SET
                 start_line = excluded.start_line,
                 end_line = excluded.end_line,
                 body = excluded.body,
                 state = excluded.state,
                 sent_at = excluded.sent_at",
        )
        .bind(row.id)
        .bind(row.project_id)
        .bind(row.session_id)
        .bind(row.subagent_id)
        .bind(row.worktree_path)
        .bind(row.file)
        .bind(row.side)
        .bind(row.start_line)
        .bind(row.end_line)
        .bind(row.snippet)
        .bind(row.body)
        .bind(row.state)
        .bind(row.created_at)
        .bind(row.sent_at)
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await
}

impl ReviewCommentRepository for SqliteReviewCommentRepository {
    fn save_all(&self, comments: &[ReviewComment]) -> Result<(), ReviewError> {
        self.gate.ensure()?;
        let rows = comments.iter().map(ReviewCommentRow::from).collect();
        let pool = self.pool.clone();
        block_on_storage(async move { upsert_all(&pool, rows).await })
            .map_err(|error| failed(error).into())
    }

    fn get(&self, id: ReviewCommentId) -> Result<Option<ReviewComment>, ReviewError> {
        Ok(self
            .select(SELECT_BY_ID, &[id.to_string()])?
            .into_iter()
            .next())
    }

    fn delete(&self, id: ReviewCommentId) -> Result<(), ReviewError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        block_on_storage(async move {
            sqlx::query("DELETE FROM review_comments WHERE id = ?")
                .bind(id.to_string())
                .execute(&pool)
                .await
        })
        .map(|_| ())
        .map_err(|error| failed(error).into())
    }

    fn of_context(
        &self,
        session_id: SessionId,
        worktree: &Path,
    ) -> Result<Vec<ReviewComment>, ReviewError> {
        self.select(
            SELECT_BY_CONTEXT,
            &[session_id.to_string(), worktree.display().to_string()],
        )
    }

    fn unsent_in(&self, worktree: &Path) -> Result<Vec<ReviewComment>, ReviewError> {
        self.select(SELECT_UNSENT_IN, &[worktree.display().to_string()])
    }
}
