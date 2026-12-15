// Offender: a handler holding the pool instead of a repository port.
use sqlx::SqlitePool;

pub struct ListSessionsHandler {
    pub(crate) pool: SqlitePool,
}
