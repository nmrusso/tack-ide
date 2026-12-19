//! The session commands are registered and reachable through the app's invoke handler (mock
//! runtime), wired to the real modules as in `run()` on a temporary database. A fake `claude` on
//! a temporary search path stands in for the real one.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use test_support::unix::symlink;

use agents::wiring::AgentHandlers;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use serde_json::{Value, json};
use sessions::wiring::SessionHandlers;
use shared::{FixedProcessEnvironment, SystemClock};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Listener, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;
use test_support::{ScratchDir, TIMEOUT, eventually_some, open_migrated_database, scratch_dir};

/// A scratch dir with a `project` folder and a fake `claude` in `bin`; removed on drop.
struct Scratch {
    dir: ScratchDir,
    bin: PathBuf,
    project: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let dir = scratch_dir();
        let bin = dir.folder("bin");
        let project = dir.folder("project");
        symlink(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fake_claude.sh"),
            bin.join("claude"),
        )
        .expect("fake claude");
        Self { dir, bin, project }
    }
}

fn app_window(scratch: &Scratch) -> WebviewWindow<MockRuntime> {
    let database = open_migrated_database(scratch.dir.path());
    let clock = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            scratch.bin.display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &settings::wiring::SettingsHandlers::in_memory(),
    );
    let sessions = SessionHandlers::new(
        database.pool().clone(),
        &projects,
        &providers,
        &terminals,
        &settings::wiring::SettingsHandlers::in_memory(),
        clock,
    );
    {
        // As the app does: its subscribers run on Tauri's runtime.
        let _runtime = tauri::async_runtime::handle().inner().enter();
        sessions
            .start_event_handlers(terminals.exits(), projects.closed())
            .expect("event handlers started");
    }

    // The notification texts are the sessions' and the subagents'.
    let agents = AgentHandlers::new(
        sessions.clone(),
        projects.clone(),
        &settings::wiring::SettingsHandlers::in_memory(),
        Arc::new(SystemClock),
    );

    let location = sessions.clone();
    let handlers = specta_builder::<MockRuntime>();
    let app = mock_builder()
        .manage(shared::OutputFlows::default())
        .manage(projects)
        .manage(providers)
        .manage(terminals)
        .manage(sessions)
        .manage(agents)
        .invoke_handler(handlers.invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    handlers.mount_events(&app).expect("events mounted");
    {
        let _runtime = tauri::async_runtime::handle().inner().enter();
        sessions::wiring::forward_events_to_ui(app.handle(), &location)
            .expect("session events forwarded");
    }
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

/// Every `session-changed` payload the UI receives from now on.
fn session_changes(window: &WebviewWindow<MockRuntime>) -> Arc<Mutex<Vec<Value>>> {
    let received = Arc::new(Mutex::new(Vec::new()));
    let sink = received.clone();
    window.listen_any("session-changed", move |event| {
        let payload = serde_json::from_str(event.payload()).expect("json payload");
        sink.lock().expect("lock").push(payload);
    });
    received
}

/// Waits for a received payload `found` accepts.
fn wait_for_change(received: &Mutex<Vec<Value>>, found: impl Fn(&Value) -> bool) -> Value {
    eventually_some(TIMEOUT, || {
        received
            .lock()
            .expect("lock")
            .iter()
            .find(|c| found(c))
            .cloned()
    })
    .expect("no such session-changed event")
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
fn creates_renames_lists_and_closes_a_session() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);
    let project = invoke(
        &window,
        "open_project",
        json!({ "command": { "path": scratch.project.display().to_string() } }),
    )
    .expect("project opened");

    let session = invoke(
        &window,
        "create_session",
        json!({
            "command": {
                "projectId": project["id"],
                "provider": "claude",
                "name": "Fix login",
                "cols": 80,
                "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect("created");
    assert_eq!(session["status"], json!({ "state": "running" }));
    assert_eq!(session["provider"], "claude");
    assert_eq!(session["cwd"], scratch.project.display().to_string());
    let id = session["id"].clone();

    let renamed = invoke(
        &window,
        "rename_session",
        json!({ "command": { "sessionId": id, "name": "Review" } }),
    )
    .expect("renamed");
    assert_eq!(renamed["name"], "Review");

    let listed = invoke(&window, "list_open_sessions", json!({})).expect("listed");
    assert_eq!(listed.as_array().map(Vec::len), Some(1));

    let closed = invoke(
        &window,
        "close_session",
        json!({ "command": { "sessionId": id } }),
    );
    assert_eq!(closed, Ok(Value::Null));
    let listed = invoke(&window, "list_open_sessions", json!({})).expect("listed");
    assert_eq!(listed, json!([]));

    window.state::<TerminalHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn an_empty_name_is_rejected_typed_for_the_ui() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);

    let error = invoke(
        &window,
        "rename_session",
        json!({ "command": { "sessionId": "01890a5d-ac96-774b-bcce-b302099a8057", "name": " " } }),
    )
    .expect_err("empty name");

    assert_eq!(error["kind"], "emptyName");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_session_in_a_project_that_is_not_open_is_rejected() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);

    let error = invoke(
        &window,
        "create_session",
        json!({
            "command": {
                "projectId": "01890a5d-ac96-774b-bcce-b302099a8057",
                "provider": "codex",
                "name": null,
                "cols": 80,
                "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect_err("project not open");

    assert_eq!(error["kind"], "projectNotOpen");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn after_a_restart_the_open_project_is_back_and_its_session_is_offered_and_restored() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);
    let project = invoke(
        &window,
        "open_project",
        json!({ "command": { "path": scratch.project.display().to_string() } }),
    )
    .expect("project opened");
    let session = invoke(
        &window,
        "create_session",
        json!({
            "command": {
                "projectId": project["id"],
                "provider": "claude",
                "name": "Fix login",
                "cols": 80,
                "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect("created");
    // Quitting, as `RunEvent::Exit` does.
    window.state::<SessionHandlers>().shutdown();
    window.state::<TerminalHandlers>().shutdown();

    let window = app_window(&scratch);
    let projects = invoke(&window, "list_open_projects", json!({})).expect("listed");
    let offered = invoke(&window, "list_restorable_sessions", json!({})).expect("listed");

    assert_eq!(projects, json!([project]));
    assert_eq!(offered.as_array().map(Vec::len), Some(1));
    let offered = &offered[0];
    assert_eq!(offered["id"], session["id"]);
    assert_eq!(offered["name"], "Fix login");
    assert_eq!(offered["provider"], "claude");
    assert_eq!(offered["projectId"], project["id"]);
    assert_eq!(offered["projectName"], project["name"]);
    assert_eq!(offered["projectRoot"], project["root"]);
    assert_eq!(offered["status"], json!({ "state": "interrupted" }));
    assert!(offered["lastActiveAt"].as_i64().is_some_and(|at| at > 0));
    assert_eq!(offered["restorable"], true);

    let restored = invoke(
        &window,
        "restore_session",
        json!({
            "command": { "sessionId": session["id"], "cols": 100, "rows": 30 },
            "onOutput": "__CHANNEL__:2"
        }),
    )
    .expect("restored");
    assert_eq!(restored["status"], json!({ "state": "running" }));
    assert_eq!(restored["providerSessionId"], session["providerSessionId"]);
    assert_eq!(
        invoke(&window, "list_restorable_sessions", json!({})),
        Ok(json!([]))
    );

    let again = invoke(
        &window,
        "restore_session",
        json!({
            "command": { "sessionId": session["id"], "cols": 100, "rows": 30 },
            "onOutput": "__CHANNEL__:3"
        }),
    )
    .expect_err("already restored");
    assert_eq!(again["kind"], "notRestorable");
    let discard = invoke(
        &window,
        "discard_restorable_sessions",
        json!({ "command": { "sessionIds": [session["id"]] } }),
    )
    .expect_err("running, not restorable");
    assert_eq!(discard["kind"], "notRestorable");

    window.state::<TerminalHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn discarding_a_session_left_open_closes_it_for_good() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);
    let project = invoke(
        &window,
        "open_project",
        json!({ "command": { "path": scratch.project.display().to_string() } }),
    )
    .expect("project opened");
    let session = invoke(
        &window,
        "create_session",
        json!({
            "command": {
                "projectId": project["id"],
                "provider": "claude",
                "cols": 80,
                "rows": 24
            },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect("created");
    window.state::<SessionHandlers>().shutdown();
    window.state::<TerminalHandlers>().shutdown();

    let window = app_window(&scratch);
    let discarded = invoke(
        &window,
        "discard_restorable_sessions",
        json!({ "command": { "sessionIds": [session["id"]] } }),
    );

    assert_eq!(discarded, Ok(Value::Null));
    assert_eq!(
        invoke(&window, "list_restorable_sessions", json!({})),
        Ok(json!([]))
    );
    let window = app_window(&scratch);
    assert_eq!(
        invoke(&window, "list_open_sessions", json!({})),
        Ok(json!([]))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn the_terminal_id_reaches_the_ui_in_the_reply_and_in_the_events_and_changes_on_restart() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);
    let changes = session_changes(&window);
    let project = invoke(
        &window,
        "open_project",
        json!({ "command": { "path": scratch.project.display().to_string() } }),
    )
    .expect("project opened");

    let session = invoke(
        &window,
        "create_session",
        json!({
            "command": { "projectId": project["id"], "provider": "claude", "cols": 80, "rows": 24 },
            "onOutput": "__CHANNEL__:1"
        }),
    )
    .expect("created");
    let first = session["terminalId"]
        .as_str()
        .expect("terminal id")
        .to_owned();
    let running = wait_for_change(&changes, |change| {
        change["change"] == "statusChanged" && change["status"]["state"] == "running"
    });
    assert_eq!(running["terminalId"], first.as_str());

    let restarted = invoke(
        &window,
        "restart_session",
        json!({
            "command": { "sessionId": session["id"], "cols": 80, "rows": 24 },
            "onOutput": "__CHANNEL__:2"
        }),
    )
    .expect("restarted");
    let second = restarted["terminalId"]
        .as_str()
        .expect("new terminal id")
        .to_owned();
    assert_ne!(second, first);
    let starting = wait_for_change(&changes, |change| {
        change["change"] == "statusChanged" && change["status"]["state"] == "starting"
    });
    assert_eq!(starting["terminalId"], Value::Null);
    let running_again = wait_for_change(&changes, |change| {
        change["change"] == "statusChanged" && change["terminalId"] == second.as_str()
    });
    assert_eq!(running_again["status"], json!({ "state": "running" }));

    let written = invoke(
        &window,
        "write_terminal",
        json!({ "command": { "terminalId": second, "data": "x" } }),
    );
    assert_eq!(written, Ok(Value::Null));

    window.state::<TerminalHandlers>().shutdown();
}

// --- the waiting-session status and notifications ---

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn the_status_commands_are_reachable() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);

    let next = invoke(&window, "next_waiting_session", json!({ "query": {} }));
    assert_eq!(next, Ok(Value::Null));
    let name = invoke(
        &window,
        "suggest_session_name",
        json!({ "query": { "projectId": "01890a5d-ac96-774b-bcce-b302099a8057", "provider": "codex" } }),
    );
    assert_eq!(name, Ok(json!("Codex 1")));
    let active = invoke(
        &window,
        "set_active_session",
        json!({ "command": { "sessionId": "01890a5d-ac96-774b-bcce-b302099a8057" } }),
    );
    assert_eq!(active, Ok(Value::Null));
    let texts = invoke(
        &window,
        "set_notification_texts",
        json!({ "command": {
            "permission": "p", "question": "q", "planApproval": "a", "waiting": "w", "finished": "f",
            "silentAgent": "No activity for {minutes} min"
        } }),
    );
    assert_eq!(texts, Ok(Value::Null));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn a_malformed_active_session_is_rejected_typed_for_the_ui() {
    let scratch = Scratch::new();
    let window = app_window(&scratch);

    let error = invoke(
        &window,
        "next_waiting_session",
        json!({ "query": { "activeSessionId": "nope" } }),
    )
    .expect_err("invalid id");

    assert_eq!(error["kind"], "invalidInput");
}
