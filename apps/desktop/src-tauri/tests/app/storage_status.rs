//! `get_storage_status` tells the UI how the database startup went (ready, newer than the app →
//! read-only, failed), through the app's invoke handler on Tauri's mock runtime. Databases live
//! in a scratch folder, never in the real data dir.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::Path;

use serde_json::{Value, json};
use sqlx::migrate::Migrator;
use storage::{Database, embedded_migrations};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindowBuilder};
use test_support::{close_database, database_file, open_migrated_database, scratch_dir};

fn latest_version() -> String {
    embedded_migrations()
        .iter()
        .map(|migration| migration.version)
        .max()
        .expect("migrations")
        .to_string()
}

fn storage_status(database: Database) -> Value {
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(database)
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let webview = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    get_ipc_response(
        &webview,
        InvokeRequest {
            cmd: "get_storage_status".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().expect("valid url"),
            body: InvokeBody::default(),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        },
    )
    .expect("the command replies")
    .deserialize()
    .expect("json reply")
}

fn open(path: &Path, migrator: &Migrator) -> Database {
    tauri::async_runtime::block_on(Database::open_with(path, migrator))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_fresh_database_is_ready_at_the_latest_schema() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());

    let status = storage_status(database);

    assert_eq!(
        status,
        json!({
            "kind": "ready",
            "schemaVersion": latest_version(),
            "migratedFrom": "0",
            "backupPath": null,
        })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_database_newer_than_the_app_is_reported_read_only_with_its_path() {
    let scratch = scratch_dir();
    close_database(open_migrated_database(scratch.path()));
    let path = database_file(scratch.path());
    let older_app =
        Migrator::with_migrations(embedded_migrations().iter().take(1).cloned().collect());
    let first = embedded_migrations()
        .iter()
        .next()
        .expect("migrations")
        .version
        .to_string();

    let status = storage_status(open(&path, &older_app));

    assert_eq!(status["kind"], "newerThanApp");
    assert_eq!(status["databaseVersion"], latest_version());
    assert_eq!(status["appVersion"], first);
    assert_eq!(status["databasePath"], path.display().to_string());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_failed_startup_reports_the_error_and_where_the_logs_are() {
    let database = Database::unavailable("no data directory");

    let status = storage_status(database);

    assert_eq!(status["kind"], "failed");
    assert_eq!(status["error"], "no data directory");
    assert_eq!(status["restoredBackupPath"], Value::Null);
    assert_eq!(status["databasePath"], Value::Null);
    assert!(
        status["logDir"]
            .as_str()
            .is_some_and(|dir| dir.ends_with("logs")),
        "{status}"
    );
}
