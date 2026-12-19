//! The language commands are registered and reachable through the app's invoke handler (mock
//! runtime): the fake language server starts on open, is connected with a message `Channel`,
//! and errors reach the UI typed.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use language::wiring::{LanguageConfig, LanguageHandlers};
use language::{LanguageId, LanguageServerCatalog, LanguageServerSpec};
use serde_json::{Value, json};
use shared::{FixedProcessEnvironment, ProcessEnvironment, SystemClock};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use test_support::{FakeTrustedRoots, trusting_everything};

/// The test's own environment with `fixtures` first on its `PATH`: the fake server is found
/// there.
fn environment_finding(fixtures: &Path) -> Arc<dyn ProcessEnvironment> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(
        std::iter::once(fixtures.to_path_buf()).chain(std::env::split_paths(&path)),
    )
    .expect("joinable PATH")
    .into_string()
    .expect("UTF-8 PATH");
    let variables = std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .filter(|(name, _)| !shared::is_same_variable(name, "PATH"))
        .chain(std::iter::once(("PATH".to_owned(), path)))
        .collect();
    Arc::new(FixedProcessEnvironment::new(variables))
}

/// The folder of the fake language server (`test_support`'s fake program in its `lsp` role).
fn fake_server_dir() -> PathBuf {
    test_support::fake_program_playing("lsp")
        .parent()
        .expect("its folder")
        .to_path_buf()
}

fn app_window() -> WebviewWindow<MockRuntime> {
    app_window_trusting(trusting_everything())
}

fn app_window_trusting(trusted: Arc<FakeTrustedRoots>) -> WebviewWindow<MockRuntime> {
    let catalog = LanguageServerCatalog::empty()
        .with_server(LanguageServerSpec::new(
            vec![LanguageId::new("fake").expect("id")],
            "tack-fake",
            Vec::new(),
            "",
        ))
        .with_server(LanguageServerSpec::new(
            vec![LanguageId::new("ghost").expect("id")],
            "ghost-language-server",
            Vec::new(),
            "npm install -g ghost-language-server",
        ));
    let fixtures = fake_server_dir();
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(shared::OutputFlows::default())
        .manage(LanguageHandlers::with_process_environment(
            Arc::new(SystemClock),
            LanguageConfig {
                catalog,
                ..LanguageConfig::default()
            },
            environment_finding(&fixtures),
            trusted,
        ))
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

fn open(window: &WebviewWindow<MockRuntime>, language: &str) -> Value {
    let root = std::env::temp_dir().canonicalize().expect("temp dir");
    invoke(
        window,
        "open_language_document",
        json!({
            "command": {
                "root": root.display().to_string(),
                "languageId": language,
                "path": root.join("main.fake").display().to_string(),
            }
        }),
    )
    .expect("opened")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn opens_connects_sends_closes_and_stops_a_server() {
    let window = app_window();

    let opened = open(&window, "fake");
    assert_eq!(opened["status"], "ready");
    assert_eq!(opened["started"], true);
    let id = opened["server"]["id"].as_str().expect("id").to_owned();
    let path = opened["server"]["documents"][0].clone();

    let connected = invoke(
        &window,
        "connect_language_server",
        json!({ "command": { "serverId": id }, "onMessage": "__CHANNEL__:1" }),
    );
    assert_eq!(connected, Ok(Value::Null));
    let listed = invoke(&window, "list_language_servers", json!({})).expect("listed");
    assert_eq!(listed[0]["id"], id.as_str());
    let sent = invoke(
        &window,
        "send_to_language_server",
        json!({ "command": { "serverId": id, "message": r#"{"jsonrpc":"2.0","method":"test/echo"}"# } }),
    );
    assert_eq!(sent, Ok(Value::Null));
    let closed = invoke(
        &window,
        "close_language_document",
        json!({ "command": { "serverId": id, "path": path } }),
    );
    assert_eq!(closed, Ok(Value::Null));
    let stopped = invoke(
        &window,
        "stop_language_server",
        json!({ "command": { "serverId": id } }),
    );
    assert_eq!(stopped, Ok(Value::Null));

    window.state::<LanguageHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_missing_server_is_reported_with_its_install_command() {
    let window = app_window();

    let opened = open(&window, "ghost");

    assert_eq!(
        opened,
        json!({
            "status": "notInstalled",
            "languageId": "ghost",
            "program": "ghost-language-server",
            "installCommand": "npm install -g ghost-language-server",
        })
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_untrusted_folder_is_reported_and_starts_nothing() {
    let window = app_window_trusting(Arc::new(FakeTrustedRoots::default()));

    let opened = open(&window, "fake");

    assert_eq!(
        opened,
        json!({ "status": "untrusted", "languageId": "fake", "program": "tack-fake" })
    );
    let listed = invoke(&window, "list_language_servers", json!({})).expect("listed");
    assert_eq!(listed, json!([]));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn errors_reach_the_ui_typed() {
    let window = app_window();

    let unknown = invoke(
        &window,
        "stop_language_server",
        json!({ "command": { "serverId": "01890a5d-ac96-774b-bcce-b302099a8057" } }),
    )
    .expect_err("unknown server");
    let malformed = invoke(
        &window,
        "send_to_language_server",
        json!({ "command": { "serverId": "nope", "message": "{}" } }),
    )
    .expect_err("malformed id");

    assert_eq!(unknown["kind"], "notFound");
    assert_eq!(malformed["kind"], "invalidInput");
}
