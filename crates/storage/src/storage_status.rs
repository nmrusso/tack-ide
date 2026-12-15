use std::path::PathBuf;

/// How the database came out of the startup sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageStatus {
    /// Up to date and writable.
    Ready {
        /// The latest migration applied (its timestamp).
        schema_version: i64,
        /// The version it was migrated from on this start (`0`: a new database); `None` when it
        /// was already up to date.
        migrated_from: Option<i64>,
        /// The copy taken before migrating, when there was one.
        backup: Option<PathBuf>,
    },
    /// Written by a newer app (it has migrations this one does not know): opened read-only.
    NewerThanApp {
        database_version: i64,
        app_version: i64,
        unknown_migrations: Vec<i64>,
    },
    /// The database could not be opened or migrated. Nothing is persisted on this run: the pool
    /// is an empty, read-only in-memory database.
    Failed {
        error: String,
        /// The backup put back in place after a failed migration.
        restored_backup: Option<PathBuf>,
    },
}

impl StorageStatus {
    pub fn is_ready(&self) -> bool {
        matches!(self, Self::Ready { .. })
    }
}
