/// SQLite's primary result codes this crate tells apart; extended codes carry them in their
/// low byte.
const SQLITE_BUSY: i64 = 5;
const SQLITE_LOCKED: i64 = 6;
const SQLITE_READONLY: i64 = 8;

/// What a failed query means to a repository: a refused write (the database only accepts
/// reads), a database another connection holds, or anything else. Its message is the error's.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StorageFailure {
    /// The database only accepts reads (newer than the app, or a failed startup): expected, the
    /// write changes nothing.
    #[error("the database only accepts reads")]
    ReadOnly,
    /// Another connection holds the lock, or no pooled connection came free in time.
    #[error("{0}")]
    Busy(String),
    #[error("{0}")]
    Failed(String),
}

impl StorageFailure {
    pub fn is_read_only(&self) -> bool {
        matches!(self, Self::ReadOnly)
    }

    /// Logs this failure at error level with `context`, unless it is a refused write (expected
    /// while the database only accepts reads), and returns it.
    #[must_use]
    pub fn logged(self, context: &str) -> Self {
        if !self.is_read_only() {
            tracing::error!(error = %self, "{context}");
        }
        self
    }
}

/// What `error` means to a repository (see [`StorageFailure`]).
pub fn classify(error: &sqlx::Error) -> StorageFailure {
    if matches!(error, sqlx::Error::PoolTimedOut) {
        return StorageFailure::Busy(error.to_string());
    }
    match primary_code(error) {
        Some(SQLITE_READONLY) => StorageFailure::ReadOnly,
        Some(SQLITE_BUSY | SQLITE_LOCKED) => StorageFailure::Busy(error.to_string()),
        _ => StorageFailure::Failed(error.to_string()),
    }
}

impl From<sqlx::Error> for StorageFailure {
    fn from(error: sqlx::Error) -> Self {
        classify(&error)
    }
}

fn primary_code(error: &sqlx::Error) -> Option<i64> {
    error
        .as_database_error()
        .and_then(sqlx::error::DatabaseError::code)
        .and_then(|code| code.parse::<i64>().ok())
        .map(|code| code & 0xff)
}
