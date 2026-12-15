//! The database, opened before any module is built (TECHNICAL.md §6.1): backed up when
//! migrations are pending, migrated, or kept read-only when a newer app wrote it. Its pool is
//! what the modules' `Sqlite*Repository` adapters are built with.

use storage::{Database, StorageStatus, default_database_path};

/// Opens `~/.local/share/tack-ide/state.db` (the OS data dir elsewhere). Blocking.
/// Never fails: the outcome is the database's status, shown by the UI (`get_storage_status`).
pub fn open_database() -> Database {
    let database = tauri::async_runtime::block_on(async {
        match default_database_path() {
            Some(path) => Database::open(&path).await,
            None => Database::unavailable("no data directory on this platform"),
        }
    });
    log_status(&database);
    database
}

fn log_status(database: &Database) {
    let path = database.path().map(|path| path.display().to_string());
    match database.status() {
        StorageStatus::Ready { .. } => {
            tracing::info!(?path, status = ?database.status(), "database ready");
        }
        StorageStatus::NewerThanApp { .. } => {
            tracing::warn!(?path, status = ?database.status(), "database newer than the app: read-only");
        }
        StorageStatus::Failed { .. } => {
            tracing::error!(?path, status = ?database.status(), "database unavailable");
        }
    }
}
