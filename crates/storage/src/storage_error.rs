use std::io;
use std::path::PathBuf;

/// What can go wrong in the startup sequence (reported as `StorageStatus::Failed`).
#[derive(Debug, thiserror::Error)]
pub(crate) enum StorageError {
    #[error("cannot create the folder {dir}: {source}")]
    CreateDir { dir: PathBuf, source: io::Error },
    #[error("cannot open the database {path}: {source}")]
    Open { path: PathBuf, source: sqlx::Error },
    #[error("cannot read the applied migrations of {path}: {source}")]
    ReadVersions { path: PathBuf, source: sqlx::Error },
    #[error("cannot back up the database to {backup}: {source}")]
    Backup {
        backup: PathBuf,
        source: sqlx::Error,
    },
    #[error("cannot remove the old backup {backup}: {source}")]
    RemoveBackup { backup: PathBuf, source: io::Error },
    #[error("migration failed: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("cannot restore the backup {backup}: {source}")]
    Restore { backup: PathBuf, source: io::Error },
}
