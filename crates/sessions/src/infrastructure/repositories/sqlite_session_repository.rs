use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard};

use shared::MutexExt;

use sqlx::sqlite::SqliteRow;
use storage::{SqlitePool, WriteGate, block_on_storage};

use crate::domain::model::session::Session;
use crate::domain::repositories::session_repository::{SessionChange, SessionRepository};
use crate::domain::types::session_error::SessionError;
use crate::infrastructure::mappers::session_row::SessionRow;
use crate::infrastructure::repositories::session_storage_error::SessionStorageError;
use shared::SessionId;

/// Sessions in the `sessions` table.
///
/// The sessions a previous run left open (`closed_at` unset) are loaded once, when it is built,
/// through `Session::from_previous_run`; the ones the user closed stay in the table but are not
/// loaded. After that reads come from memory (a session's terminal only exists in this run)
/// and every save writes the row first (insert, or update keeping `created_at`), then memory; a
/// save that changes nothing the row holds (output activity, report times) skips the write.
/// An update changes the session in memory and writes its row only when it says what is saved
/// changed; one whose write failed is remembered (`unsaved`) and written by the next save or
/// update of that session. This run is the database's only writer.
///
/// When the database only accepts reads (newer than the app, or a failed startup) or the rows
/// cannot be loaded, saves fail with `StorageReadOnly` and change nothing.
pub(crate) struct SqliteSessionRepository {
    pool: SqlitePool,
    stored: Mutex<Stored>,
    gate: WriteGate,
}

/// The sessions in memory, and the ones changed there whose row could not be written.
struct Stored {
    sessions: HashMap<SessionId, Session>,
    unsaved: HashSet<SessionId>,
}

impl SqliteSessionRepository {
    /// Loads the sessions left open in `pool`. Blocking. Never fails: see the type's docs.
    pub(crate) fn load(pool: SqlitePool) -> Self {
        let loading = pool.clone();
        let loaded_rows = block_on_storage(async move { select_open(&loading).await })
            .and_then(|rows| sessions_of(&rows));
        let (sessions, loaded) = match loaded_rows {
            Ok(sessions) => (sessions, true),
            Err(error) => {
                tracing::error!(%error, "cannot load the sessions: nothing will be saved");
                (HashMap::new(), false)
            }
        };
        let gate = if loaded {
            WriteGate::probe(&pool)
        } else {
            WriteGate::closed()
        };
        tracing::info!(
            open_sessions = sessions.len(),
            writable = gate.accepts_writes(),
            "sessions loaded"
        );
        Self {
            pool,
            stored: Mutex::new(Stored {
                sessions,
                unsaved: HashSet::new(),
            }),
            gate,
        }
    }

    fn stored(&self) -> MutexGuard<'_, Stored> {
        // The maps stay consistent even if a holder panicked: every update is a single call.
        self.stored.lock_unpoisoned()
    }

    /// Writes `row`, the row of session `id`. Blocking.
    fn write(&self, id: SessionId, row: SessionRow) -> Result<(), SessionError> {
        let pool = self.pool.clone();
        block_on_storage(async move { upsert(&pool, row).await })
            .map_err(|source| SessionStorageError::SaveSession { id, source }.into())
    }
}

fn row_of(session: &Session) -> Result<SessionRow, SessionError> {
    SessionRow::try_from(session).map_err(|source| {
        SessionStorageError::UnstorableSession {
            id: session.id(),
            source,
        }
        .into()
    })
}

async fn select_open(pool: &SqlitePool) -> Result<Vec<SqliteRow>, sqlx::Error> {
    sqlx::query(
        "SELECT id, project_id, provider, name, cwd, provider_session_id, status, exit_code,
                failure_message, tab_order, created_at, last_active_at, closed_at, launch_options,
                work_worktree, conversation_seen
         FROM sessions
         WHERE closed_at IS NULL",
    )
    .fetch_all(pool)
    .await
}

/// Whether the row of session `id` says that it was not closed.
async fn is_left_open(pool: &SqlitePool, id: SessionId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sessions WHERE id = ? AND closed_at IS NULL)")
        .bind(id.to_string())
        .fetch_one(pool)
        .await
}

/// The sessions `rows` hold; a row that cannot be one is skipped (and logged, on the calling
/// thread).
fn sessions_of(rows: &[SqliteRow]) -> Result<HashMap<SessionId, Session>, sqlx::Error> {
    let mut sessions = HashMap::new();
    for row in rows {
        let row = SessionRow::read(row)?;
        let id = row.id.clone();
        match row.into_session() {
            Ok(session) => {
                sessions.insert(session.id(), session);
            }
            Err(reason) => {
                tracing::warn!(session_id = %id, reason = %shared::error_chain(&reason), "skipping an unreadable session row");
            }
        }
    }
    Ok(sessions)
}

async fn upsert(pool: &SqlitePool, row: SessionRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sessions (id, project_id, provider, name, cwd, provider_session_id, status,
                               exit_code, failure_message, tab_order, created_at, last_active_at,
                               closed_at, launch_options, work_worktree, conversation_seen)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (id) DO UPDATE SET
             name = excluded.name,
             cwd = excluded.cwd,
             provider_session_id = excluded.provider_session_id,
             status = excluded.status,
             exit_code = excluded.exit_code,
             failure_message = excluded.failure_message,
             tab_order = excluded.tab_order,
             last_active_at = excluded.last_active_at,
             closed_at = excluded.closed_at,
             launch_options = excluded.launch_options,
             work_worktree = excluded.work_worktree,
             conversation_seen = excluded.conversation_seen",
    )
    .bind(row.id)
    .bind(row.project_id)
    .bind(row.provider)
    .bind(row.name)
    .bind(row.cwd)
    .bind(row.provider_session_id)
    .bind(row.status)
    .bind(row.exit_code)
    .bind(row.failure_message)
    .bind(row.tab_order)
    .bind(row.created_at)
    .bind(row.last_active_at)
    .bind(row.closed_at)
    .bind(row.launch_options)
    .bind(row.work_worktree)
    .bind(row.conversation_seen)
    .execute(pool)
    .await
    .map(|_| ())
}

impl SessionRepository for SqliteSessionRepository {
    fn save(&self, session: Session) -> Result<(), SessionError> {
        self.gate.ensure()?;
        let id = session.id();
        let row = row_of(&session)?;
        let unchanged = {
            let stored = self.stored();
            !stored.unsaved.contains(&id)
                && stored.sessions.get(&id).is_some_and(|saved| {
                    SessionRow::try_from(saved).is_ok_and(|saved| saved == row)
                })
        };
        if !unchanged {
            self.write(id, row)?;
        }
        // Unchanged: only what is not saved changed (output activity, report times).
        let mut stored = self.stored();
        stored.unsaved.remove(&id);
        stored.sessions.insert(id, session);
        Ok(())
    }

    fn update(&self, id: SessionId, change: SessionChange<'_>) -> Result<(), SessionError> {
        let row = {
            let mut stored = self.stored();
            let Stored { sessions, unsaved } = &mut *stored;
            let session = sessions
                .get_mut(&id)
                .ok_or(SessionError::SessionNotFound(id))?;
            if !change(session) && !unsaved.contains(&id) {
                return Ok(());
            }
            row_of(session)
        };
        // Refused by the gate, nothing is written in this run: no write to catch up on.
        self.gate.ensure()?;
        let written = row.and_then(|row| self.write(id, row));
        let mut stored = self.stored();
        if written.is_ok() {
            stored.unsaved.remove(&id);
        } else {
            stored.unsaved.insert(id);
        }
        written
    }

    fn get(&self, id: SessionId) -> Option<Session> {
        self.stored().sessions.get(&id).cloned()
    }

    fn is_known_closed(&self, id: SessionId) -> bool {
        if let Some(session) = self.get(id) {
            return !session.is_open();
        }
        // Not loaded: closed by a previous run, or its row could not be read. The row says which.
        let pool = self.pool.clone();
        match block_on_storage(async move { is_left_open(&pool, id).await }) {
            Ok(left_open) => !left_open,
            Err(error) => {
                tracing::warn!(%error, session_id = %id, "cannot tell whether a session is closed");
                false
            }
        }
    }

    fn all(&self) -> Vec<Session> {
        self.stored().sessions.values().cloned().collect()
    }

    fn visit(&self, visit: &mut dyn FnMut(&Session)) {
        for session in self.stored().sessions.values() {
            visit(session);
        }
    }
}
