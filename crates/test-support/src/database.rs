use std::path::{Path, PathBuf};

use storage::{Database, StorageStatus};

/// The database file the helpers below use in `dir`.
pub fn database_file(dir: &Path) -> PathBuf {
    dir.join("state.db")
}

/// Opens (creating and migrating) the database in `dir`, as the app does at startup.
pub fn open_migrated_database(dir: &Path) -> Database {
    runtime().block_on(Database::open(&database_file(dir)))
}

/// Closes every connection (checkpointing the WAL), as the app does on exit.
pub fn close_database(database: Database) {
    runtime().block_on(database.close());
}

/// Marks the database in `dir` as written by a newer app (a migration this one does not know),
/// then opens it: read-only.
pub fn reopen_newer_than_app(dir: &Path) -> Database {
    runtime().block_on(async {
        let database = Database::open(&database_file(dir)).await;
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (99991231235959, 'from a newer app', 1, X'00', 0)",
        )
        .execute(database.pool())
        .await
        .expect("future migration recorded");
        database.close().await;
    });
    let database = open_migrated_database(dir);
    assert!(
        matches!(database.status(), StorageStatus::NewerThanApp { .. }),
        "{:?}",
        database.status()
    );
    database
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
}
