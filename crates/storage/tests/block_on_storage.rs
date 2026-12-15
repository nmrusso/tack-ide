//! The bridge the modules' `Sqlite*Repository` adapters run their queries through: from
//! synchronous code anywhere (no runtime, a current-thread runtime, a runtime worker, a
//! `spawn_blocking` thread), on the storage runtime's own worker, never on a thread per call
//! (the thread count: `block_on_storage_threads.rs`).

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
use std::sync::Arc;

use storage::{Database, block_on_storage};
use support::{database_in, migrations_up_to, migrator};
use test_support::{ScratchDir, scratch_dir};

/// Opening is not `Send` (sqlx's migrator): it runs on a test runtime, as the app opens it on
/// Tauri's before any module is built.
fn open(path: &Path, migrations: i64) -> Database {
    test_runtime().block_on(Database::open_with(
        path,
        &migrator(migrations_up_to(migrations)),
    ))
}

fn test_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
}

fn open_ready(scratch: &ScratchDir) -> Database {
    open(&database_in(scratch), 1)
}

fn count_notes(database: &Database) -> i64 {
    let pool = database.pool().clone();
    block_on_storage(async move {
        sqlx::query_scalar("SELECT COUNT(*) FROM notes")
            .fetch_one(&pool)
            .await
    })
    .expect("count")
}

fn insert_note(database: &Database, body: &str) -> Result<(), sqlx::Error> {
    let pool = database.pool().clone();
    let body = body.to_owned();
    block_on_storage(async move {
        sqlx::query("INSERT INTO notes (body) VALUES (?)")
            .bind(body)
            .execute(&pool)
            .await
    })
    .map(|_| ())
}

#[test]
fn runs_a_query_from_plain_synchronous_code() {
    let scratch = scratch_dir();
    let database = open_ready(&scratch);

    insert_note(&database, "one").expect("insert");

    assert_eq!(count_notes(&database), 1);
    block_on_storage(database.close());
}

#[test]
fn runs_a_query_from_inside_a_current_thread_runtime() {
    let scratch = scratch_dir();
    let database = open_ready(&scratch);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");

    runtime.block_on(async {
        insert_note(&database, "one").expect("insert");
        assert_eq!(count_notes(&database), 1);
    });
}

#[test]
fn runs_queries_from_runtime_workers_without_leaking_connections() {
    let scratch = scratch_dir();
    let database = Arc::new(open_ready(&scratch));
    let runtime = test_runtime();

    runtime.block_on(async {
        let mut tasks = Vec::new();
        // More writes than pooled connections: each one must go back to the pool.
        for n in 0..20 {
            let database = database.clone();
            tasks.push(tokio::spawn(async move {
                insert_note(&database, &format!("note {n}")).expect("insert");
            }));
        }
        for task in tasks {
            task.await.expect("task");
        }
    });

    assert_eq!(count_notes(&database), 20);
}

#[test]
fn runs_a_query_from_inside_spawn_blocking() {
    let scratch = scratch_dir();
    let database = Arc::new(open_ready(&scratch));
    let runtime = test_runtime();

    let count = runtime.block_on(async {
        let database = database.clone();
        tokio::task::spawn_blocking(move || {
            insert_note(&database, "one").expect("insert");
            count_notes(&database)
        })
        .await
        .expect("blocking task")
    });

    assert_eq!(count, 1);
}

#[test]
fn the_future_runs_on_the_storage_runtime_not_on_a_thread_of_its_own() {
    let runtime = test_runtime();

    let thread_name = runtime.block_on(async {
        tokio::task::spawn_blocking(|| {
            block_on_storage(async { std::thread::current().name().map(str::to_owned) })
        })
        .await
        .expect("blocking task")
    });

    assert_eq!(thread_name.as_deref(), Some("storage-bridge"));
}

#[test]
fn a_panicking_future_panics_in_the_caller() {
    let outcome = std::panic::catch_unwind(|| {
        block_on_storage(async { panic!("query exploded") });
    });

    let payload = outcome.expect_err("the caller panics");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"query exploded"));
}
