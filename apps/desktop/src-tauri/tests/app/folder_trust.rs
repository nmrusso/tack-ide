//! Folder trust end to end, through the app's invoke handler (mock runtime), with the Project
//! module on a temporary database and the Language module's fake server: opening a folder starts
//! no server that runs its code until its project is trusted, its worktree follows, and the server
//! stops when the folder is no longer trusted: the trust is taken back, or another project (or
//! none) decides about it.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use language::wiring::{LanguageConfig, LanguageHandlers};
use language::{LanguageId, LanguageServerCatalog, LanguageServerSpec};
use projects::wiring::ProjectHandlers;
use serde_json::{Value, json};
use shared::{FixedProcessEnvironment, SystemClock};
use tack_ide_lib::bindings::specta_builder;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use test_support::{TIMEOUT, eventually, git, open_migrated_database, scratch_dir};

/// The folder of the fake language server, then the test's own `PATH` (its `python3`).
fn environment() -> Arc<FixedProcessEnvironment> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../crates/language/tests/infrastructure/fixtures");
    let path = std::env::var("PATH").unwrap_or_default();
    Arc::new(FixedProcessEnvironment::new(vec![(
        "PATH".to_owned(),
        format!("{}:{path}", fixtures.display()),
    )]))
}

/// The app's window with its projects in `data` and one server for `fake` files, which counts as
/// running workspace code; wired as the composition root does.
fn window_on(data: &Path) -> WebviewWindow<MockRuntime> {
    let database = open_migrated_database(data);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let language = LanguageHandlers::with_process_environment(
        Arc::new(SystemClock),
        LanguageConfig {
            catalog: LanguageServerCatalog::empty().with_server(LanguageServerSpec::new(
                vec![LanguageId::new("fake").expect("id")],
                "fake_lsp.py",
                Vec::new(),
                "",
            )),
            ..LanguageConfig::default()
        },
        environment(),
        projects.trusted_roots(),
    );
    let runtime = tauri::async_runtime::handle();
    let entered = runtime.inner().enter();
    language
        .follow_trust_changes(
            projects.trust_changed(),
            projects.opened(),
            projects.closed(),
        )
        .expect("follows trust");
    drop(entered);
    let app = mock_builder()
        .manage(database)
        .manage(projects)
        .manage(language)
        .invoke_handler(specta_builder::<MockRuntime>().invoke_handler())
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds")
}

fn invoke(window: &WebviewWindow<MockRuntime>, command: &str, args: Value) -> Value {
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
    .expect("accepted")
}

/// The status `open_language_document` answers for a file of `root`.
fn open_status(window: &WebviewWindow<MockRuntime>, root: &Path) -> Value {
    invoke(
        window,
        "open_language_document",
        json!({ "command": {
            "root": root.display().to_string(),
            "languageId": "fake",
            "path": root.join("main.fake").display().to_string(),
        } }),
    )["status"]
        .clone()
}

fn set_trust(window: &WebviewWindow<MockRuntime>, project_id: &Value, trusted: bool) {
    let project = invoke(
        window,
        "set_project_trust",
        json!({ "command": { "projectId": project_id, "trusted": trusted } }),
    );
    assert_eq!(project["trusted"], trusted);
}

/// Opens `folder` as a project; returns its id.
fn open_project(window: &WebviewWindow<MockRuntime>, folder: &Path) -> Value {
    invoke(
        window,
        "open_project",
        json!({ "command": { "path": folder.display().to_string() } }),
    )["id"]
        .clone()
}

/// Waits until the only live servers are those of `roots`.
fn only_live(window: &WebviewWindow<MockRuntime>, roots: &[&Path]) -> bool {
    let expected: Vec<Value> = roots.iter().map(|root| json!(root)).collect();
    eventually(TIMEOUT, || {
        let live = invoke(window, "list_language_servers", json!({}));
        let live: Vec<Value> = live
            .as_array()
            .into_iter()
            .flatten()
            .map(|server| server["root"].clone())
            .collect();
        live == expected
    })
}

/// A repository at `app` with a worktree beside it, at `app-fix`.
fn repository_with_a_worktree(app: &Path) -> PathBuf {
    let fix = app.with_file_name("app-fix");
    git(app, &["init", "--quiet"]);
    git(app, &["commit", "--quiet", "--allow-empty", "-m", "start"]);
    let path = fix.to_str().expect("utf-8");
    git(app, &["worktree", "add", "--quiet", "--detach", path]);
    fix
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folders_server_waits_for_its_project_to_be_trusted_and_stops_when_it_no_longer_is() {
    let scratch = scratch_dir();
    let app = scratch.folder("app");
    let fix = repository_with_a_worktree(&app);
    let window = window_on(&scratch.path().join("data"));
    let project = invoke(
        &window,
        "open_project",
        json!({ "command": { "path": app.display().to_string() } }),
    );
    assert_eq!(project["trusted"], false);

    assert_eq!(open_status(&window, &app), "untrusted");
    assert_eq!(open_status(&window, &fix), "untrusted");
    let decided = invoke(
        &window,
        "get_folder_trust",
        json!({ "query": { "path": fix.display().to_string() } }),
    );
    assert_eq!(
        decided,
        json!({ "trusted": false, "projectId": project["id"] })
    );

    set_trust(&window, &project["id"], true);
    assert_eq!(open_status(&window, &app), "ready");
    assert_eq!(open_status(&window, &fix), "ready");
    assert_eq!(
        open_status(&window, &scratch.folder("stranger")),
        "untrusted",
        "a folder in no project"
    );

    set_trust(&window, &project["id"], false);
    let live = || invoke(&window, "list_language_servers", json!({}));
    assert!(
        eventually(TIMEOUT, || live() == json!([])),
        "still live: {}",
        live()
    );
    assert_eq!(open_status(&window, &app), "untrusted");

    window.state::<LanguageHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T6: the app's IPC refuses the test webview's origin on Windows"
)]
fn opening_an_untrusted_project_inside_a_trusted_one_stops_the_server_running_there() {
    let scratch = scratch_dir();
    let app = scratch.folder("app");
    let inner = scratch.folder("app/vendor/inner");
    let window = window_on(&scratch.path().join("data"));
    let outer = open_project(&window, &app);
    set_trust(&window, &outer, true);
    assert_eq!(open_status(&window, &app), "ready");
    assert_eq!(open_status(&window, &inner), "ready");

    open_project(&window, &inner);

    assert!(only_live(&window, &[&app]), "the inner one stops");
    assert_eq!(open_status(&window, &inner), "untrusted");
    window.state::<LanguageHandlers>().shutdown();
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn closing_a_project_stops_the_servers_of_its_worktrees_and_not_its_own() {
    let scratch = scratch_dir();
    let app = scratch.folder("app");
    let fix = repository_with_a_worktree(&app);
    let window = window_on(&scratch.path().join("data"));
    let project = open_project(&window, &app);
    set_trust(&window, &project, true);
    assert_eq!(open_status(&window, &app), "ready");
    assert_eq!(open_status(&window, &fix), "ready");

    invoke(
        &window,
        "close_project",
        json!({ "command": { "projectId": project } }),
    );

    assert!(only_live(&window, &[&app]), "the worktree's one stops");
    assert_eq!(open_status(&window, &fix), "untrusted");
    window.state::<LanguageHandlers>().shutdown();
}
