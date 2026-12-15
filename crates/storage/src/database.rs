use std::future::Future;
use std::path::{Path, PathBuf};

use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{ConnectOptions, Connection, SqliteConnection, SqlitePool};

use crate::backups;
use crate::block_on_storage::bridge;
use crate::migrations::{applied_versions, embedded_migrations, known_versions};
use crate::private_files;
use crate::storage_error::StorageError;
use crate::storage_status::StorageStatus;

const MAX_CONNECTIONS: u32 = 4;

/// The app's SQLite database after the startup sequence: a pool for the repositories and how
/// the startup went. Cheap to clone (the pool is shared).
#[derive(Debug, Clone)]
pub struct Database {
    pool: SqlitePool,
    status: StorageStatus,
    /// The file; `None` when there was none to open (`Database::unavailable`).
    path: Option<PathBuf>,
}

impl Database {
    /// Opens `path` with the embedded migrations (see [`Database::open_with`]).
    pub async fn open(path: &Path) -> Self {
        Self::open_with(path, embedded_migrations()).await
    }

    /// The startup sequence (TECHNICAL.md §6.1) on `path` with `migrator`:
    ///
    /// 1. Create its folder and open it (created when missing).
    /// 2. Migrations applied that `migrator` does not know → a newer app wrote it: read-only.
    /// 3. Pending migrations on an existing file → back it up to `<file>.bak-<from_version>`
    ///    (keeping the last [`BACKUPS_KEPT`](crate::BACKUPS_KEPT)), then run them, each in its
    ///    own transaction.
    /// 4. A migration fails → put the backup back (or remove the file this start created).
    ///
    /// Never fails: anything that goes wrong is a [`StorageStatus::Failed`] with an empty,
    /// read-only in-memory pool, so the app can start and show it.
    pub async fn open_with(path: &Path, migrator: &Migrator) -> Self {
        match startup(path, migrator).await {
            Ok((pool, status)) => Self {
                pool,
                status,
                path: Some(path.to_path_buf()),
            },
            Err(failure) => {
                tracing::error!(error = %failure.error, path = %path.display(), "database startup failed");
                Self::failed(
                    failure.error.to_string(),
                    failure.restored_backup,
                    Some(path),
                )
            }
        }
    }

    /// A database that could not even be located (no data folder): failed, nothing persisted.
    pub fn unavailable(error: impl Into<String>) -> Self {
        Self::failed(error.into(), None, None)
    }

    /// The pool the `Sqlite*Repository` adapters use. Writes fail unless [`Self::is_writable`].
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub fn status(&self) -> &StorageStatus {
        &self.status
    }

    /// The database file (also for a failed startup); `None` when there was none to open.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn is_writable(&self) -> bool {
        self.status.is_ready()
    }

    /// Closes every connection (checkpointing the WAL). Call once, on exit. The future owns
    /// the pool, so it can also be handed to [`block_on_storage`](crate::block_on_storage).
    pub fn close(&self) -> impl Future<Output = ()> + Send + 'static {
        let pool = self.pool.clone();
        async move { pool.close().await }
    }

    fn failed(error: String, restored_backup: Option<PathBuf>, path: Option<&Path>) -> Self {
        Self {
            pool: in_memory_read_only_pool(),
            status: StorageStatus::Failed {
                error,
                restored_backup,
            },
            path: path.map(Path::to_path_buf),
        }
    }
}

struct Failure {
    error: StorageError,
    restored_backup: Option<PathBuf>,
}

impl From<StorageError> for Failure {
    fn from(error: StorageError) -> Self {
        Self {
            error,
            restored_backup: None,
        }
    }
}

/// How the file's applied migrations compare with the ones this app knows.
struct Versions {
    /// The latest migration applied (`0`: a new database).
    database: i64,
    /// The latest migration this app knows.
    app: i64,
    /// Applied, but unknown to this app: a newer app wrote the file.
    unknown: Vec<i64>,
    /// Known, but not applied yet.
    pending: usize,
}

async fn startup(path: &Path, migrator: &Migrator) -> Result<(SqlitePool, StorageStatus), Failure> {
    let existed = path.exists();
    let connection = open_connection(path).await?;
    let (connection, versions) = check_versions(connection, path, existed, migrator).await?;
    if !versions.unknown.is_empty() {
        connection.close().await.ok();
        return open_newer_than_app(path, versions).await;
    }
    let status = if versions.pending > 0 {
        migrate(connection, path, existed, migrator, &versions).await?
    } else {
        connection.close().await.ok();
        StorageStatus::Ready {
            schema_version: versions.database,
            migrated_from: None,
            backup: None,
        }
    };
    let pool = writable_pool(path).await.map_err(open_error(path))?;
    Ok((pool, status))
}

/// Creates the file's folder and opens the file, created when missing (step 1), both private to
/// the user (SQLite gives the WAL and shared-memory files the mode of the database's).
async fn open_connection(path: &Path) -> Result<SqliteConnection, StorageError> {
    if let Some(dir) = path.parent() {
        private_files::create_private_dir(dir).map_err(|source| StorageError::CreateDir {
            dir: dir.to_path_buf(),
            source,
        })?;
    }
    if !path.exists() {
        // One that cannot be created is reported by SQLite, below.
        private_files::create_private_file(path).ok();
    }
    SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .connect()
        .await
        .map_err(open_error(path))
}

/// Compares the applied migrations with `migrator`'s (step 2). A file this start created and
/// cannot read is removed.
async fn check_versions(
    mut connection: SqliteConnection,
    path: &Path,
    existed: bool,
    migrator: &Migrator,
) -> Result<(SqliteConnection, Versions), StorageError> {
    let applied = match applied_versions(&mut connection).await {
        Ok(applied) => applied,
        Err(source) => {
            connection.close().await.ok();
            if !existed {
                backups::discard(path).ok();
            }
            return Err(StorageError::ReadVersions {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let known = known_versions(migrator);
    let versions = Versions {
        database: applied.last().copied().unwrap_or(0),
        app: known.last().copied().unwrap_or(0),
        unknown: applied.difference(&known).copied().collect(),
        pending: known.difference(&applied).count(),
    };
    Ok((connection, versions))
}

/// A newer app wrote the file: open it read-only, untouched.
async fn open_newer_than_app(
    path: &Path,
    versions: Versions,
) -> Result<(SqlitePool, StorageStatus), Failure> {
    tracing::warn!(
        database_version = versions.database,
        app_version = versions.app,
        unknown = ?versions.unknown,
        "the database was written by a newer app: read-only"
    );
    let pool = read_only_pool(path).await.map_err(open_error(path))?;
    let status = StorageStatus::NewerThanApp {
        database_version: versions.database,
        app_version: versions.app,
        unknown_migrations: versions.unknown,
    };
    Ok((pool, status))
}

/// Backs an existing file up, then runs the pending migrations, each in its own transaction
/// (step 3). A failure puts the backup back, or removes the file this start created (step 4).
async fn migrate(
    mut connection: SqliteConnection,
    path: &Path,
    existed: bool,
    migrator: &Migrator,
    versions: &Versions,
) -> Result<StorageStatus, Failure> {
    let backup = if existed {
        match back_up_and_rotate(&mut connection, path, versions.database).await {
            Ok(backup) => Some(backup),
            Err(error) => {
                connection.close().await.ok();
                return Err(error.into());
            }
        }
    } else {
        None
    };
    tracing::info!(
        from = versions.database,
        to = versions.app,
        pending = versions.pending,
        backup = ?backup,
        "migrating the database"
    );
    let migrated = migrator.run(&mut connection).await;
    connection.close().await.ok();
    if let Err(error) = migrated {
        return Err(undo_failed_migration(path, backup, error.into()));
    }
    Ok(StorageStatus::Ready {
        schema_version: versions.app,
        migrated_from: Some(versions.database),
        backup,
    })
}

/// Copies the file to `<file>.bak-<from_version>`, keeping the last
/// [`BACKUPS_KEPT`](crate::BACKUPS_KEPT). A rotation that fails is only logged.
async fn back_up_and_rotate(
    connection: &mut SqliteConnection,
    path: &Path,
    from_version: i64,
) -> Result<PathBuf, StorageError> {
    let backup = backups::backup_path(path, from_version);
    backups::back_up(connection, &backup).await?;
    match backups::rotate(path, &backup) {
        Ok(removed) if !removed.is_empty() => {
            tracing::info!(?removed, "old database backups removed");
        }
        Ok(_) => {}
        Err(error) => tracing::warn!(%error, "cannot rotate the database backups"),
    }
    Ok(backup)
}

/// The one way a failed open of `path` is reported.
fn open_error(path: &Path) -> impl FnOnce(sqlx::Error) -> StorageError + '_ {
    move |source| StorageError::Open {
        path: path.to_path_buf(),
        source,
    }
}

/// Never leaves a half-migrated file: the backup goes back, or the file this start created goes.
fn undo_failed_migration(path: &Path, backup: Option<PathBuf>, error: StorageError) -> Failure {
    match backup {
        Some(backup) => match backups::restore(path, &backup) {
            Ok(()) => {
                tracing::warn!(backup = %backup.display(), "database backup restored");
                Failure {
                    error,
                    restored_backup: Some(backup),
                }
            }
            Err(restore_error) => {
                tracing::error!(%restore_error, "cannot restore the database backup");
                Failure {
                    error,
                    restored_backup: None,
                }
            }
        },
        None => {
            if let Err(discard_error) = backups::discard(path) {
                tracing::error!(%discard_error, "cannot remove the half-migrated new database");
            }
            error.into()
        }
    }
}

fn file_options(path: &Path) -> SqliteConnectOptions {
    SqliteConnectOptions::new().filename(path)
}

async fn writable_pool(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    SqlitePoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect_with(
            file_options(path)
                .journal_mode(SqliteJournalMode::Wal)
                .synchronous(SqliteSynchronous::Normal),
        )
        .await
}

/// Every connection refuses writes (`query_only`); the journal mode is left as the file has it.
async fn read_only_pool(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    SqlitePoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect_with(file_options(path).pragma("query_only", "ON"))
        .await
}

/// One connection kept for the whole run (each in-memory connection is its own database). The
/// pool's upkeep task runs on the storage runtime, which outlives any caller's.
fn in_memory_read_only_pool() -> SqlitePool {
    let _storage_runtime = bridge().enter();
    let options = SqliteConnectOptions::new()
        .in_memory(true)
        .pragma("query_only", "ON");
    SqlitePoolOptions::new()
        .max_connections(1)
        .min_connections(1)
        .idle_timeout(None)
        .max_lifetime(None)
        .connect_lazy_with(options)
}
