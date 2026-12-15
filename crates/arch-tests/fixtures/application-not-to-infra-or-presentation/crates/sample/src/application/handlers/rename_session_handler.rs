// Offender: a handler naming the SQLite implementation instead of the domain port.
use crate::infrastructure::repositories::sqlite_session_repository::SqliteSessionRepository;

pub struct RenameSessionHandler {
    pub repository: SqliteSessionRepository,
}
