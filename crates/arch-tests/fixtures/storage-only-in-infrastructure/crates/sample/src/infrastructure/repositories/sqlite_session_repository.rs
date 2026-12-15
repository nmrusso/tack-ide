// Allowed: infrastructure is where the database is used.
use storage::{SqlitePool, block_on_storage};

pub(crate) struct SqliteSessionRepository {
    pool: SqlitePool,
}

impl SqliteSessionRepository {
    pub(crate) fn count(&self) -> i64 {
        block_on_storage(sqlx::query_scalar("SELECT COUNT(*) FROM sessions").fetch_one(&self.pool))
            .unwrap_or(0)
    }
}

// Its port lives in the domain (`repository-ports-in-domain`).
impl crate::domain::repositories::session_repository::SessionRepository for SqliteSessionRepository {}
