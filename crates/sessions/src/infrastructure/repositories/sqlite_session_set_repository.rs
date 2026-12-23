use projects::ProjectId;
use storage::{SqlitePool, WriteGate, block_on_storage};

use shared::SessionId;

use crate::domain::model::session_set::{SessionSet, SessionSetId};
use crate::domain::repositories::session_set_repository::SessionSetRepository;
use crate::domain::types::session_error::SessionError;
use crate::infrastructure::mappers::session_set_row::SessionSetRow;
use crate::infrastructure::repositories::session_storage_error::SessionStorageError;

macro_rules! select_sets {
    ($filter:literal) => {
        concat!(
            "SELECT id, project_id, kind, name, entries, layout, created_at, updated_at ",
            "FROM session_sets WHERE ",
            $filter
        )
    };
}

const SELECT_BY_ID: &str = select_sets!("id = ?");
const SELECT_BY_PROJECT: &str = select_sets!("project_id = ?");

/// Session sets in the `session_sets` table, read on demand (a project has few). Rows that
/// cannot be read (written by a newer app) are skipped.
///
/// When the database only accepts reads (newer than the app, or a failed startup) saves and
/// deletes fail with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteSessionSetRepository {
    pool: SqlitePool,
    gate: WriteGate,
}

/// The sets a statement found.
struct FoundSets {
    sets: Vec<SessionSet>,
    /// `false` when a row was skipped.
    all_read: bool,
}

impl SqliteSessionSetRepository {
    /// Blocking (asks the database whether it takes writes).
    pub(crate) fn new(pool: SqlitePool) -> Self {
        let gate = WriteGate::probe(&pool);
        Self { pool, gate }
    }

    /// The sets `sql` (one of the `SELECT_*` statements) finds with `bind`.
    fn select(&self, sql: &'static str, bind: String) -> Result<FoundSets, SessionError> {
        let pool = self.pool.clone();
        let rows =
            block_on_storage(async move { sqlx::query(sql).bind(bind).fetch_all(&pool).await })
                .map_err(|source| SessionStorageError::ReadSets { source })?;
        let mut sets = Vec::with_capacity(rows.len());
        let mut all_read = true;
        for row in &rows {
            let row = SessionSetRow::read(row)
                .map_err(|source| SessionStorageError::ReadSets { source })?;
            let id = row.id.clone();
            match row.into_set() {
                Ok(set) => sets.push(set),
                Err(reason) => {
                    all_read = false;
                    tracing::warn!(set_id = %id, reason = %shared::error_chain(&reason), "skipping an unreadable session set row");
                }
            }
        }
        Ok(FoundSets { sets, all_read })
    }
}

async fn upsert(pool: &SqlitePool, row: SessionSetRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO session_sets (id, project_id, kind, name, entries, layout, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (id) DO UPDATE SET
             kind = excluded.kind,
             name = excluded.name,
             entries = excluded.entries,
             layout = excluded.layout,
             updated_at = excluded.updated_at",
    )
    .bind(row.id)
    .bind(row.project_id)
    .bind(row.kind)
    .bind(row.name)
    .bind(row.entries)
    .bind(row.layout)
    .bind(row.created_at)
    .bind(row.updated_at)
    .execute(pool)
    .await
    .map(|_| ())
}

impl SessionSetRepository for SqliteSessionSetRepository {
    fn save(&self, set: SessionSet) -> Result<(), SessionError> {
        self.gate.ensure()?;
        let row = SessionSetRow::try_from(&set).map_err(|source| {
            SessionError::from(SessionStorageError::UnstorableSet {
                id: set.id(),
                source,
            })
        })?;
        let pool = self.pool.clone();
        block_on_storage(async move { upsert(&pool, row).await }).map_err(|source| {
            SessionStorageError::SaveSet {
                id: set.id(),
                source,
            }
            .into()
        })
    }

    fn get(&self, id: SessionSetId) -> Result<Option<SessionSet>, SessionError> {
        Ok(self
            .select(SELECT_BY_ID, id.to_string())?
            .sets
            .into_iter()
            .next())
    }

    fn of_project(&self, project_id: ProjectId) -> Result<Vec<SessionSet>, SessionError> {
        Ok(self.select(SELECT_BY_PROJECT, project_id.to_string())?.sets)
    }

    fn may_hold(&self, project_id: ProjectId, session_id: SessionId) -> bool {
        match self.select(SELECT_BY_PROJECT, project_id.to_string()) {
            Ok(found) => !found.all_read || found.sets.iter().any(|set| set.holds(session_id)),
            Err(error) => {
                tracing::warn!(%error, %session_id, "cannot tell whether a set holds a session");
                true
            }
        }
    }

    fn delete(&self, id: SessionSetId) -> Result<(), SessionError> {
        self.gate.ensure()?;
        let pool = self.pool.clone();
        block_on_storage(async move {
            sqlx::query("DELETE FROM session_sets WHERE id = ?")
                .bind(id.to_string())
                .execute(&pool)
                .await
        })
        .map(|_| ())
        .map_err(|source| SessionStorageError::DeleteSet { id, source }.into())
    }
}
