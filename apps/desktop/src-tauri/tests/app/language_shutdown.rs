//! No orphan language servers: when the app's event loop ends (`RunEvent::Exit`), the
//! composition root's run-event handler stops every language server and the helpers it
//! started. Driven on Tauri's mock runtime with the Language module's fake server script.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on a timeout"
)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use language::wiring::{LanguageConfig, LanguageHandlers};
use language::{
    ConnectLanguageServerCommand, LanguageClient, LanguageId, LanguageServerCatalog,
    LanguageServerSpec, OpenLanguageDocumentCommand, SendToLanguageServerCommand,
};
use serde_json::{Value, json};
use settings::wiring::SettingsHandlers;
use shared::{FixedProcessEnvironment, ProcessEnvironment, SystemClock};
use tack_ide_lib::app_state::AppState;
use tack_ide_lib::shutdown::on_run_event;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;
use test_support::{
    TIMEOUT, eventually, eventually_some, process_is_gone, scratch_dir, trusting_everything,
};

#[derive(Default)]
struct Client(Mutex<Vec<Value>>);

impl LanguageClient for Client {
    fn message(&self, message: String) {
        let parsed = serde_json::from_str(&message).expect("json");
        self.0.lock().expect("lock").push(parsed);
    }

    fn reply(&self, _message: String) {}

    fn exited(&self, _exit_code: Option<i32>) {}
}

/// Terminals as the app builds them (`TerminalHandlers::new`), in this process's environment.
fn terminal_handlers() -> TerminalHandlers {
    TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    )
}

fn fake_server_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crates/language/tests/infrastructure/fixtures")
}

/// The test's own environment with `fixtures` first on its `PATH`: the fake server is found
/// there, the `python3` it runs with on the rest.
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
        .filter(|(name, _)| name != "PATH")
        .chain(std::iter::once(("PATH".to_owned(), path)))
        .collect();
    Arc::new(FixedProcessEnvironment::new(variables))
}

fn app() -> App<MockRuntime> {
    // Stubborn: it ignores `exit` and the end of its input, so only the kill ends it.
    let catalog = LanguageServerCatalog::empty().with_server(LanguageServerSpec::new(
        vec![LanguageId::new("fake").expect("id")],
        "fake_lsp.py",
        vec!["--stubborn".to_owned()],
        "",
    ));
    let language = LanguageHandlers::with_process_environment(
        Arc::new(SystemClock),
        LanguageConfig {
            catalog,
            ..LanguageConfig::default()
        },
        environment_finding(&fake_server_dir()),
        trusting_everything(),
    );
    let app = mock_builder()
        .manage(AppState::new())
        // `run()` always manages both; the exit handler stops terminals first.
        .manage(terminal_handlers())
        .manage(language)
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    app
}

/// Starts the fake server in `root` and has it start a helper; returns (server pid, helper pid).
fn server_with_helper(app: &App<MockRuntime>, root: &Path) -> (u32, u32) {
    let language = app.state::<LanguageHandlers>();
    let client = Arc::new(Client::default());
    let view = language
        .open_language_document
        .handle(OpenLanguageDocumentCommand {
            root: root.display().to_string(),
            language_id: "fake".to_owned(),
            path: root.join("main.fake").display().to_string(),
        })
        .expect("opened");
    let view = serde_json::to_value(view).expect("json");
    let server_id = view["server"]["id"].as_str().expect("server id").to_owned();
    language
        .connect_language_server
        .handle(
            ConnectLanguageServerCommand {
                server_id: server_id.clone(),
            },
            client.clone(),
        )
        .expect("connected");
    let pid = |id: i64, method: &str| {
        language
            .send_to_language_server
            .handle(SendToLanguageServerCommand {
                server_id: server_id.clone(),
                message: json!({ "jsonrpc": "2.0", "id": id, "method": method }).to_string(),
            })
            .expect("sent");
        let pid = eventually_some(TIMEOUT, || {
            client
                .0
                .lock()
                .expect("lock")
                .iter()
                .find(|message| message["id"] == id)
                .and_then(|message| message["result"]["pid"].as_u64())
        })
        .unwrap_or_else(|| panic!("no answer to {method}"));
        u32::try_from(pid).expect("pid")
    };
    (pid(1, "test/info"), pid(2, "test/spawnChild"))
}

/// Runs the app until its last window closes, with the run-event handler `run()` uses.
fn close_the_app(app: App<MockRuntime>) {
    app.run(|handle, event| {
        if matches!(event, RunEvent::Ready) {
            handle
                .get_webview_window("main")
                .expect("main window")
                .close()
                .expect("close requested");
        }
        on_run_event(handle, &event);
    });
}

fn is_alive(pid: u32) -> bool {
    !process_is_gone(pid)
}

/// A `SIGKILL` is delivered shortly after it is sent.
fn is_gone_soon(pid: u32) -> bool {
    eventually(TIMEOUT, || process_is_gone(pid))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn closing_the_app_stops_every_language_server_and_its_helpers() {
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let app = app();
    let (server, helper) = server_with_helper(&app, &root);
    assert!(is_alive(server) && is_alive(helper));

    close_the_app(app);

    assert!(!is_alive(server), "the language server outlived the app");
    assert!(is_gone_soon(helper), "the server's helper outlived the app");
}
