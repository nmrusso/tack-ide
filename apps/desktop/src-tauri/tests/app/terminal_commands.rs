//! The terminal commands are registered and reachable through the app's invoke handler (mock
//! runtime): a real shell is spawned with an output `Channel`, and errors reach the UI typed.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::sync::Arc;

use serde_json::{Value, json};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;

/// Terminals as the app builds them (`TerminalHandlers::new`), in this process's environment,
/// plain terminals running `/bin/sh` (the shell chosen in Settings → General).
pub fn terminal_handlers() -> TerminalHandlers {
    let settings = settings::wiring::SettingsHandlers::in_memory();
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                shell: Some("/bin/sh".to_owned()),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("shell chosen");
    TerminalHandlers::new(
        Arc::new(shared::FixedProcessEnvironment::new(
            std::env::vars().collect(),
        )),
        &settings,
    )
}

fn app_window() -> WebviewWindow<MockRuntime> {
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(shared::OutputFlows::default())
        .manage(terminal_handlers())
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

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn spawns_a_shell_with_an_output_channel_and_kills_it() {
    let window = app_window();
    let cwd = std::env::temp_dir().canonicalize().expect("temp dir");

    let view = invoke(
        &window,
        "spawn_terminal",
        json!({
            "command": {
                "sessionId": "01890a5d-ac96-774b-bcce-b302099a8057",
                "cwd": cwd.display().to_string(),
                "cols": 80,
                "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect("spawned");
    assert_eq!(view["status"], json!({ "state": "running" }));
    let id = view["id"].as_str().expect("terminal id").to_owned();

    let resized = invoke(
        &window,
        "resize_terminal",
        json!({ "command": { "terminalId": id, "cols": 100, "rows": 30 } }),
    );
    assert_eq!(resized, Ok(Value::Null));
    let written = invoke(
        &window,
        "write_terminal",
        json!({ "command": { "terminalId": id, "data": "echo hi\r" } }),
    );
    assert_eq!(written, Ok(Value::Null));
    let killed = invoke(
        &window,
        "kill_terminal",
        json!({ "command": { "terminalId": id } }),
    );
    assert_eq!(killed, Ok(Value::Null));

    window.state::<TerminalHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_unknown_terminal_is_rejected_as_not_found() {
    let window = app_window();

    let error = invoke(
        &window,
        "kill_terminal",
        json!({ "command": { "terminalId": "01890a5d-ac96-774b-bcce-b302099a8057" } }),
    )
    .expect_err("unknown terminal");

    assert_eq!(error["kind"], "notFound");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_invalid_size_is_rejected_as_invalid_input() {
    let window = app_window();

    let error = invoke(
        &window,
        "resize_terminal",
        json!({ "command": { "terminalId": "x", "cols": 0, "rows": 24 } }),
    )
    .expect_err("invalid size");

    assert_eq!(error["kind"], "invalidInput");
}
