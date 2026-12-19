//! `ping` round-trips through the same invoke handler the app registers (tauri-specta builder),
//! on Tauri's mock runtime: the IPC request goes in by name, the serialized reply comes out.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{WebviewUrl, WebviewWindowBuilder};

fn invoke(command: &str) -> Result<serde_json::Value, serde_json::Value> {
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    let webview = WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");

    get_ipc_response(
        &webview,
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: "tauri://localhost".parse().expect("valid url"),
            body: InvokeBody::default(),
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
fn ping_replies_pong_through_the_registered_invoke_handler() {
    assert_eq!(invoke("ping"), Ok(serde_json::json!("pong")));
}

#[test]
fn an_unregistered_command_is_rejected() {
    assert!(invoke("not_a_command").is_err());
}
