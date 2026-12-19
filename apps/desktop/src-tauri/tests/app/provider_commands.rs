//! `list_providers` and `list_provider_models` are registered and reachable through the app's invoke handler (mock runtime).
//! The search path is empty, so no real CLI is ever run.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::sync::Arc;

use providers::wiring::ProviderHandlers;
use serde_json::{Value, json};
use shared::FixedProcessEnvironment;
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindow, WebviewWindowBuilder};

fn app_window() -> WebviewWindow<MockRuntime> {
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(ProviderHandlers::new(
            Arc::new(FixedProcessEnvironment::new(vec![(
                "PATH".to_owned(),
                String::new(),
            )])),
            None,
            None,
        ))
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

fn invoke(command: &str, args: Value) -> Value {
    get_ipc_response(
        &app_window(),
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
    .expect("answered")
    .deserialize()
    .expect("json reply")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn lists_every_provider_as_not_installed_on_an_empty_path() {
    let reply = invoke("list_providers", json!({}));

    assert_eq!(
        reply,
        json!([
            {
                "kind": "claude",
                "status": { "state": "notInstalled" },
                "cliCompatibility": { "state": "unknown", "testedRange": "2.1.x" },
            },
            {
                "kind": "codex",
                "status": { "state": "notInstalled" },
                "cliCompatibility": { "state": "unknown", "testedRange": "0.169.x" },
            },
        ])
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn lists_the_models_of_a_provider_without_its_cli() {
    let claude = invoke(
        "list_provider_models",
        json!({ "query": { "provider": "claude" } }),
    );
    let codex = invoke(
        "list_provider_models",
        json!({ "query": { "provider": "codex" } }),
    );

    assert_eq!(claude[0], json!({ "id": "opus", "name": "opus" }));
    assert_eq!(codex, json!([]));
}
