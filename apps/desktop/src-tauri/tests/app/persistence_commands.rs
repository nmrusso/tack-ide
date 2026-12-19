//! The persistence commands through the app's invoke handler (mock runtime), wired as in `run()`
//! on a temporary database (never the real data dir): recent projects, the UI language setting,
//! the app settings (read, update, reset), and the `storageReadOnly` error kind when the
//! database only accepts reads.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::Path;
use std::sync::Arc;

use projects::wiring::ProjectHandlers;
use serde_json::{Value, json};
use settings::wiring::SettingsHandlers;
use shared::SystemClock;
use storage::Database;
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use test_support::{open_migrated_database, reopen_newer_than_app, scratch_dir};

/// The Project and Settings modules on `database`, as `run()` builds them.
fn app_window(database: &Database) -> WebviewWindow<MockRuntime> {
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let settings = SettingsHandlers::new(database.pool().clone());
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(projects)
        .manage(settings)
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

fn invoke(window: &WebviewWindow<MockRuntime>, command: &str, args: Value) -> Result<Value, Value> {
    get_ipc_response(
        window,
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().expect("valid url"),
            body: InvokeBody::Json(args),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        },
    )
    .map(|body| body.deserialize().expect("json reply"))
}

fn open_project(window: &WebviewWindow<MockRuntime>, folder: &Path) -> Result<Value, Value> {
    invoke(
        window,
        "open_project",
        json!({ "command": { "path": folder.display().to_string() } }),
    )
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn recent_projects_list_the_closed_and_the_open_ones_flagged_most_recent_first() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let window = app_window(&database);
    let alpha = open_project(&window, &scratch.folder("alpha")).expect("opened");
    std::thread::sleep(std::time::Duration::from_millis(5));
    open_project(&window, &scratch.folder("beta")).expect("opened");
    invoke(
        &window,
        "close_project",
        json!({ "command": { "projectId": alpha["id"] } }),
    )
    .expect("closed");

    let recent = invoke(&window, "list_recent_projects", json!({})).expect("listed");

    let recent = recent.as_array().expect("a list");
    assert_eq!(recent.len(), 2);
    assert_eq!(recent[0]["name"], "beta");
    assert_eq!(recent[0]["isOpen"], true);
    assert_eq!(recent[1]["id"], alpha["id"]);
    assert_eq!(recent[1]["isOpen"], false);
    assert_eq!(recent[1]["root"], alpha["root"]);
    assert!(
        recent[1]["lastOpenedAt"]
            .as_f64()
            .is_some_and(|at| at > 0.0)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn the_ui_language_is_system_until_set_and_then_persisted() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let window = app_window(&database);
    assert_eq!(
        invoke(&window, "get_ui_language", json!({})),
        Ok(json!("system"))
    );

    let saved = invoke(
        &window,
        "set_ui_language",
        json!({ "command": { "language": "es" } }),
    );

    assert_eq!(saved, Ok(json!("es")));
    let restarted = app_window(&database);
    assert_eq!(
        invoke(&restarted, "get_ui_language", json!({})),
        Ok(json!("es"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_read_only_database_rejects_changes_with_the_storage_read_only_kind() {
    let scratch = scratch_dir();
    let database = reopen_newer_than_app(scratch.path());
    let window = app_window(&database);

    let project = open_project(&window, &scratch.folder("alpha")).expect_err("read-only");
    let language = invoke(
        &window,
        "set_ui_language",
        json!({ "command": { "language": "en" } }),
    )
    .expect_err("read-only");

    assert_eq!(project["kind"], "storageReadOnly");
    assert_eq!(language["kind"], "storageReadOnly");
    assert_eq!(
        invoke(&window, "get_ui_language", json!({})),
        Ok(json!("system"))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn settings_are_read_changed_reset_and_persisted_through_the_commands() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let window = app_window(&database);
    let defaults = invoke(&window, "get_settings", json!({})).expect("read");
    assert_eq!(defaults["terminal"]["fontSize"], json!(13.0));
    assert_eq!(defaults["general"]["defaultWorktreeMode"], "off");

    let saved = invoke(
        &window,
        "update_settings",
        json!({ "command": {
            "general": { "defaultWorktreeMode": "ask", "stallToolAfterSecs": 600 },
            "terminal": { "fontSize": 15, "cursorStyle": "bar" },
            "keybindings": { "set": { "palette.open": "Ctrl+Shift+P", "files.toggle": null } },
            "languageServers": { "set": { "python": { "command": "basedpyright-langserver", "args": ["--stdio"] } } }
        } }),
    )
    .expect("saved");
    assert_eq!(saved["terminal"]["fontSize"], json!(15.0));
    assert_eq!(saved["keybindings"]["files.toggle"], Value::Null);

    let restarted = app_window(&database);
    assert_eq!(invoke(&restarted, "get_settings", json!({})), Ok(saved));
    let reset = invoke(
        &restarted,
        "reset_settings",
        json!({ "command": { "section": "terminal" } }),
    )
    .expect("reset");
    assert_eq!(reset["terminal"]["fontSize"], json!(13.0));
    assert_eq!(reset["general"]["defaultWorktreeMode"], "ask");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_invalid_setting_is_rejected_with_the_invalid_input_kind() {
    let scratch = scratch_dir();
    let database = open_migrated_database(scratch.path());
    let window = app_window(&database);

    let rejected = invoke(
        &window,
        "update_settings",
        json!({ "command": { "terminal": { "fontSize": 500 } } }),
    )
    .expect_err("rejected");

    assert_eq!(rejected["kind"], "invalidInput");
    assert!(
        rejected["message"]
            .as_str()
            .is_some_and(|message| message.contains("terminal.fontSize")),
        "{rejected}"
    );
}
