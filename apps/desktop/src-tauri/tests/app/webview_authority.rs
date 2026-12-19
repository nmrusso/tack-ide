//! Who may call the app's commands: its own webviews only, whatever URL a request carries. Runs
//! on the mock runtime with the app's real configuration and capabilities, guarded by the same
//! function as `run()`.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::sync::Arc;

use agents::wiring::AgentHandlers;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use runs::wiring::{PreviewSetup, RunHandlers, RunModules, preview_label};
use runs::{
    PickMode, PreviewHost, PreviewId, PreviewNavigation, PreviewRect, PreviewSpec, RunError,
    SnapshotArea,
};
use serde_json::{Value, json};
use sessions::wiring::SessionHandlers;
use settings::wiring::SettingsHandlers;
use shared::{Clock, FixedProcessEnvironment, SystemClock};
use storage::Database;
use tack_ide_lib::bindings::specta_builder;
use tack_ide_lib::webview_authority;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::{InvokeRequest, WebviewBuilder};
use tauri::window::WindowBuilder;
use tauri::{App, LogicalPosition, LogicalSize, Webview, WebviewUrl, Window};
use terminals::wiring::TerminalHandlers;
use test_support::{ScratchDir, close_database, open_migrated_database, scratch_dir};

use crate::APP_URL;

/// The app's own origins: what Tauri treats as local (the dev server's, the bundle's on this
/// platform).
fn app_urls() -> [String; 3] {
    [
        "http://localhost:1420/".to_owned(),
        APP_URL.to_owned(),
        format!("{APP_URL}/index.html"),
    ]
}
const PREVIEWED_PAGE: &str = "http://localhost:5173/";

struct NoWebviews;

impl PreviewHost for NoWebviews {
    fn open(&self, _: &PreviewSpec) -> Result<(), RunError> {
        Ok(())
    }
    fn close(&self, _: PreviewId) -> Result<(), RunError> {
        Ok(())
    }
    fn set_bounds(&self, _: PreviewId, _: PreviewRect) -> Result<(), RunError> {
        Ok(())
    }
    fn set_visible(&self, _: PreviewId, _: bool) -> Result<(), RunError> {
        Ok(())
    }
    fn navigate(&self, _: PreviewId, _: &PreviewNavigation) -> Result<(), RunError> {
        Ok(())
    }
    fn start_picking(&self, _: PreviewId, _: PickMode) -> Result<(), RunError> {
        Ok(())
    }
    fn stop_picking(&self, _: PreviewId) -> Result<(), RunError> {
        Ok(())
    }
    fn takes_snapshots(&self) -> bool {
        true
    }
    fn snapshot(&self, _: PreviewId, _: SnapshotArea) -> Result<Vec<u8>, RunError> {
        Ok(Vec::new())
    }
}

/// The Runs module as `run()` wires it, on a temporary database and without native webviews.
fn run_handlers(database: &Database, data: &ScratchDir) -> RunHandlers {
    let pool = database.pool().clone();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let environment = Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        String::new(),
    )]));
    let settings = SettingsHandlers::in_memory();
    let projects = ProjectHandlers::new(pool.clone(), clock.clone());
    let providers = ProviderHandlers::new(environment.clone(), None, None);
    let terminals = TerminalHandlers::new(environment, &settings);
    let sessions = SessionHandlers::new(
        pool.clone(),
        &projects,
        &providers,
        &terminals,
        &settings,
        clock.clone(),
    );
    let agents = AgentHandlers::new(sessions.clone(), projects, &settings, clock.clone());
    RunHandlers::new(
        pool,
        RunModules {
            terminals: &terminals,
            sessions: &sessions,
            agents: &agents,
        },
        PreviewSetup {
            host: Box::new(|_| Arc::new(NoWebviews)),
            files_dir: data.path().join("preview"),
            refused_ports: vec![1420],
        },
        clock,
    )
}

struct TestApp {
    _app: App<MockRuntime>,
    window: Window<MockRuntime>,
    database: Option<Database>,
    _data: ScratchDir,
}

impl Drop for TestApp {
    fn drop(&mut self) {
        if let Some(database) = self.database.take() {
            close_database(database);
        }
    }
}

impl TestApp {
    #[expect(
        clippy::large_stack_frames,
        reason = "`generate_context!` builds the app's configuration and capabilities once per test"
    )]
    fn start() -> Self {
        let data = scratch_dir();
        let database = open_migrated_database(data.path());
        let mut context = tauri::generate_context!();
        // No folder of the real app is created: the mock webviews still make their data folder.
        context.config_mut().identifier = String::new();
        let commands = specta_builder::<MockRuntime>();
        let builder = mock_builder()
            .manage(run_handlers(&database, &data))
            .plugin(runs::wiring::preview_plugin());
        let app = webview_authority::guard(builder, commands.invoke_handler(), context.config())
            .build(context)
            .expect("mock app builds");
        let window = WindowBuilder::new(&app, "main")
            .build()
            .expect("mock window builds");
        Self {
            _app: app,
            window,
            database: Some(database),
            _data: data,
        }
    }

    /// A webview of the main window, as the previews are.
    fn webview(&self, label: &str) -> Webview<MockRuntime> {
        self.window
            .add_child(
                WebviewBuilder::new(label, WebviewUrl::default()),
                LogicalPosition::new(0, 0),
                LogicalSize::new(100, 100),
            )
            .expect("mock webview builds")
    }
}

/// A child webview as the caller of a request (`get_ipc_response` takes a webview window's).
struct Caller<'a>(&'a Webview<MockRuntime>);

impl AsRef<Webview<MockRuntime>> for Caller<'_> {
    fn as_ref(&self) -> &Webview<MockRuntime> {
        self.0
    }
}

fn invoke(
    webview: &Webview<MockRuntime>,
    url: &str,
    command: &str,
    args: Value,
) -> Result<Value, Value> {
    get_ipc_response(
        &Caller(webview),
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: url.parse().expect("valid url"),
            body: InvokeBody::Json(args),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_owned(),
        },
    )
    .map(|body| body.deserialize().expect("json reply"))
}

#[test]
fn a_preview_calls_no_app_command_from_any_url() {
    let app = TestApp::start();
    let preview = app.webview(&preview_label(PreviewId::new()));

    for url in app_urls()
        .iter()
        .map(String::as_str)
        .chain([PREVIEWED_PAGE])
    {
        for command in ["ping", "list_runs", "write_file", "type_into_session"] {
            let refused = invoke(&preview, url, command, json!({})).expect_err(command);

            let reason = refused.as_str().unwrap_or_default();
            assert!(reason.contains("not allowed"), "{command} {url}: {reason}");
        }
    }
}

#[test]
fn a_webview_the_app_does_not_know_calls_no_app_command() {
    let app = TestApp::start();

    for label in ["other", "main-created-0", "diff-2"] {
        let webview = app.webview(label);
        assert!(invoke(&webview, APP_URL, "ping", json!({})).is_err());
    }
}

#[test]
fn the_app_s_own_webviews_call_app_commands() {
    let app = TestApp::start();

    for label in ["main", "diff"] {
        let webview = app.webview(label);
        for url in app_urls() {
            assert_eq!(invoke(&webview, &url, "ping", json!({})), Ok(json!("pong")));
        }
    }
}

#[test]
fn a_main_webview_on_a_foreign_page_calls_no_app_command() {
    let app = TestApp::start();
    let main = app.webview("main");

    assert!(invoke(&main, "https://example.com/", "ping", json!({})).is_err());
}

#[test]
fn a_main_webview_on_another_platform_s_app_origin_calls_no_app_command() {
    let app = TestApp::start();
    let main = app.webview("main");

    for origin in [
        "tauri://localhost",
        "http://tauri.localhost",
        "https://tauri.localhost",
    ]
    .into_iter()
    .filter(|origin| *origin != APP_URL)
    {
        assert!(
            invoke(&main, origin, "ping", json!({})).is_err(),
            "{origin}"
        );
    }
}

#[test]
fn a_preview_s_page_still_picks() {
    let app = TestApp::start();
    let main = app.webview("main");
    let opened = invoke(
        &main,
        APP_URL,
        "open_preview",
        json!({ "command": {
            "worktree": null,
            "runId": null,
            "url": PREVIEWED_PAGE,
            "bounds": { "x": 0.0, "y": 0.0, "width": 100.0, "height": 100.0 },
            "visible": true,
        }}),
    )
    .expect("opened");
    let id = opened["id"].as_str().expect("the preview's id").to_owned();
    invoke(
        &main,
        APP_URL,
        "start_preview_picking",
        json!({ "command": { "previewId": id, "mode": "element" } }),
    )
    .expect("picking");
    let preview = app.webview(&format!("preview-{id}"));

    let picked = invoke(
        &preview,
        PREVIEWED_PAGE,
        "plugin:preview|pick",
        json!({ "payload": { "kind": "cancel" } }),
    );

    assert_eq!(picked, Ok(Value::Null));
}

#[test]
fn a_preview_calls_no_other_plugin() {
    let app = TestApp::start();
    let preview = app.webview(&preview_label(PreviewId::new()));

    for url in app_urls()
        .iter()
        .map(String::as_str)
        .chain([PREVIEWED_PAGE])
    {
        for command in [
            "plugin:event|listen",
            "plugin:webview|create_webview_window",
            "plugin:opener|open_url",
        ] {
            assert!(
                invoke(&preview, url, command, json!({})).is_err(),
                "{command}"
            );
        }
    }
}
