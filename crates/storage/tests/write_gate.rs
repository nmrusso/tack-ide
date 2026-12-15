//! The write gate the modules' `Sqlite*Repository` adapters share: asked once when built whether
//! the database accepts writes, and `classify`, which tells a refused write and a busy database
//! from any other storage failure.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

#[expect(
    dead_code,
    reason = "shared by the storage test binaries; each uses only part of it"
)]
mod support;

use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};
use storage::{Database, StorageFailure, WriteGate, block_on_storage, classify};
use support::{database_in, migrations_up_to, migrator};
use test_support::scratch_dir;

fn open(path: &Path, migrations: i64) -> Database {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(Database::open_with(
            path,
            &migrator(migrations_up_to(migrations)),
        ))
}

fn insert_note(database: &Database) -> Result<(), sqlx::Error> {
    let pool = database.pool().clone();
    block_on_storage(async move {
        sqlx::query("INSERT INTO notes (body) VALUES ('note')")
            .execute(&pool)
            .await
    })
    .map(|_| ())
}

#[test]
fn a_ready_database_lets_writes_through() {
    let scratch = scratch_dir();
    let database = open(&database_in(&scratch), 1);

    let gate = WriteGate::probe(database.pool());

    assert!(gate.accepts_writes());
    assert_eq!(gate.ensure(), Ok(()));
    block_on_storage(database.close());
}

#[test]
fn a_database_newer_than_the_app_is_refused_as_read_only() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    block_on_storage(open(&path, 2).close());
    let database = open(&path, 1);

    let gate = WriteGate::probe(database.pool());

    assert!(!gate.accepts_writes());
    assert_eq!(gate.ensure(), Err(StorageFailure::ReadOnly));
    let refused = insert_note(&database).expect_err("read-only");
    assert_eq!(classify(&refused), StorageFailure::ReadOnly);
    block_on_storage(database.close());
}

#[test]
fn a_failed_startup_is_refused() {
    let database = Database::unavailable("no data directory");

    let gate = WriteGate::probe(database.pool());

    assert_eq!(gate.ensure(), Err(StorageFailure::ReadOnly));
}

#[test]
fn a_closed_gate_refuses_writes_whatever_the_database() {
    let gate = WriteGate::closed();

    assert!(!gate.accepts_writes());
    assert_eq!(gate.ensure(), Err(StorageFailure::ReadOnly));
}

#[test]
fn a_write_while_another_connection_holds_the_lock_is_busy() {
    let scratch = scratch_dir();
    let path = database_in(&scratch);
    block_on_storage(open(&path, 1).close());

    let refused = block_on_storage(async move {
        let mut holder = SqliteConnectOptions::new()
            .filename(&path)
            .connect()
            .await
            .expect("holder");
        sqlx::query("BEGIN EXCLUSIVE")
            .execute(&mut holder)
            .await
            .expect("lock");
        let mut writer = SqliteConnectOptions::new()
            .filename(&path)
            .busy_timeout(Duration::ZERO)
            .connect()
            .await
            .expect("writer");
        let refused = sqlx::query("INSERT INTO notes (body) VALUES ('late')")
            .execute(&mut writer)
            .await
            .expect_err("locked");
        writer.close().await.ok();
        holder.close().await.ok();
        refused
    });

    assert!(
        matches!(classify(&refused), StorageFailure::Busy(_)),
        "{refused}"
    );
}

#[test]
fn any_other_error_keeps_its_message() {
    let scratch = scratch_dir();
    let database = open(&database_in(&scratch), 1);
    let pool = database.pool().clone();

    let error = block_on_storage(async move {
        sqlx::query("INSERT INTO missing VALUES (1)")
            .execute(&pool)
            .await
    })
    .expect_err("no such table");

    assert_eq!(classify(&error), StorageFailure::Failed(error.to_string()));
    assert_eq!(classify(&error).to_string(), error.to_string());
    block_on_storage(database.close());
}
