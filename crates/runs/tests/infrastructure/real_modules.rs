use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;

use agents::wiring::AgentHandlers;
use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::ProviderHandlers;
use runs::wiring::{PreviewSetup, RunHandlers, RunModules};
use runs::{
    CapturePreviewCommand, ListRunConfigurationsQuery, ListRunsQuery, OpenPreviewCommand, PickMode,
    PreviewAnnotationView, PreviewHost, PreviewId, PreviewNavigation, PreviewRect, PreviewRectView,
    PreviewSpec, ReadPreviewSnapshotQuery, RunConfigurationView, RunError, RunPortView,
    RunStatusView, RunView, SaveRunConfigurationCommand, SendPreviewAnnotationsCommand,
    SnapshotArea, SnapshotAreaView, StartRunCommand, StopRunCommand,
};
use sessions::wiring::SessionHandlers;
use settings::wiring::SettingsHandlers;
use shared::{Clock, FixedProcessEnvironment, SystemClock};
use storage::Database;
use terminals::KillAllTerminalsCommand;
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, close_database, eventually, open_migrated_database, reopen_newer_than_app,
    scratch_dir,
};

/// The smallest valid PNG header: what the fake host "captures".
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

#[derive(Default)]
pub struct FakeHost {
    opened: std::sync::Mutex<Vec<PreviewSpec>>,
}

impl PreviewHost for FakeHost {
    fn open(&self, spec: &PreviewSpec) -> Result<(), RunError> {
        self.opened
            .lock()
            .expect("opened previews")
            .push(spec.clone());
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
        Ok(PNG.to_vec())
    }
}

struct App {
    terminals: TerminalHandlers,
    runs: RunHandlers,
    host: Arc<FakeHost>,
    project_id: String,
    root: ScratchDir,
    data: ScratchDir,
    database: Option<Database>,
}

impl Drop for App {
    fn drop(&mut self) {
        self.terminals
            .kill_all_terminals
            .handle(KillAllTerminalsCommand);
        if let Some(database) = self.database.take() {
            close_database(database);
        }
    }
}

pub fn build(database: &Database, data: &Path) -> (TerminalHandlers, RunHandlers, Arc<FakeHost>) {
    let pool = database.pool().clone();
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let projects = ProjectHandlers::new(pool.clone(), clock.clone());
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            data.display().to_string(),
        )])),
        None,
        None,
    );
    let terminals = TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &SettingsHandlers::in_memory(),
    );
    let sessions = SessionHandlers::new(
        pool.clone(),
        &projects,
        &providers,
        &terminals,
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let agents = AgentHandlers::new(
        sessions.clone(),
        projects,
        &SettingsHandlers::in_memory(),
        clock.clone(),
    );
    let host = Arc::new(FakeHost::default());
    let runs = RunHandlers::new(
        pool,
        RunModules {
            terminals: &terminals,
            sessions: &sessions,
            agents: &agents,
        },
        PreviewSetup {
            host: {
                let host = host.clone();
                Box::new(move |_previews| host)
            },
            files_dir: data.join("preview"),
            refused_ports: vec![1420],
        },
        clock,
    );
    // The subscribers run on Tauri's runtime, as in the app.
    let runtime = tauri::async_runtime::handle();
    let _subscribers_run_on = runtime.inner().enter();
    runs.start_event_handlers(terminals.exits())
        .expect("started on Tauri's runtime");
    (terminals, runs, host)
}

/// The app's modules on a temporary database, with a project on an empty temporary folder.
fn start() -> App {
    let root = scratch_dir();
    let data = scratch_dir();
    let database = open_migrated_database(data.path());
    let (terminals, runs, host) = build(&database, data.path());
    let project_id = open_project(&database, root.path());
    App {
        terminals,
        runs,
        host,
        project_id,
        root,
        data,
        database: Some(database),
    }
}

fn open_project(database: &Database, root: &Path) -> String {
    ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock))
        .open_project
        .handle(OpenProjectCommand {
            path: root.display().to_string(),
        })
        .expect("project opened")
        .id
}

/// The run configurations the app lists for a project at `root`.
pub fn configurations_in(root: &Path) -> Vec<RunConfigurationView> {
    let data = scratch_dir();
    let database = open_migrated_database(data.path());
    let (_, runs, _) = build(&database, data.path());
    let listed = runs
        .list_run_configurations
        .handle(ListRunConfigurationsQuery {
            project_id: open_project(&database, root),
            worktree: Some(root.display().to_string()),
        })
        .expect("listed");
    close_database(database);
    listed
}

impl App {
    fn worktree(&self) -> String {
        self.root.path().display().to_string()
    }

    fn save(
        &self,
        name: &str,
        command: &str,
        port: Option<u16>,
    ) -> Result<RunConfigurationView, RunError> {
        self.runs
            .save_run_configuration
            .handle(SaveRunConfigurationCommand {
                project_id: self.project_id.clone(),
                key: None,
                name: name.to_owned(),
                command: command.to_owned(),
                cwd: String::new(),
                env: Vec::new(),
                port: port.map(|default_port| RunPortView {
                    var: "PORT".to_owned(),
                    default_port,
                }),
                url_pattern: None,
            })
    }

    fn start(&self, key: &str) -> RunView {
        self.runs
            .start_run
            .handle(StartRunCommand {
                project_id: self.project_id.clone(),
                configuration_key: key.to_owned(),
                worktree: self.worktree(),
                session_id: sessions::SessionId::new().to_string(),
                subagent_id: None,
                cols: 80,
                rows: 24,
            })
            .expect("started")
    }

    fn run(&self, id: &str) -> RunView {
        self.runs
            .list_runs
            .handle(ListRunsQuery {})
            .into_iter()
            .find(|run| run.id == id)
            .expect("listed")
    }

    fn configurations(&self) -> Vec<RunConfigurationView> {
        self.runs
            .list_run_configurations
            .handle(ListRunConfigurationsQuery {
                project_id: self.project_id.clone(),
                worktree: Some(self.worktree()),
            })
            .expect("listed")
    }
}

fn alive(pid: &str) -> bool {
    pid.trim().parse().is_ok_and(test_support::process_exists)
}

#[test]
fn a_real_run_gets_a_free_port_announces_its_url_and_stops_with_its_children() {
    let app = start();
    // Someone else holds the default port.
    let taken = TcpListener::bind("0.0.0.0:0").expect("a port");
    let default_port = taken.local_addr().expect("addr").port();
    let pid_file = app.root.path().join("child.pid");
    // A child in the background, its pid in the file, then the URL, in `sh` or PowerShell.
    let command = if cfg!(windows) {
        format!(
            "$child = Start-Process -FilePath ping.exe -ArgumentList '-n','30','127.0.0.1' -NoNewWindow -PassThru; \
             Set-Content -Path '{}' -Value $child.Id; \
             Write-Output ('listening on http://0.0.0.0:' + $env:PORT + '/'); \
             Wait-Process -Id $child.Id",
            // Windows PowerShell's `Set-Content` cannot write to a `\\?\` path.
            pid_file.display().to_string().trim_start_matches(r"\\?\")
        )
    } else {
        format!(
            "sleep 30 & echo $! > '{}'; printf 'listening on http://0.0.0.0:%s/\\n' \"$PORT\"; wait",
            pid_file.display()
        )
    };
    let configuration = app
        .save("server", &command, Some(default_port))
        .expect("saved");

    let run = app.start(&configuration.key);

    let port = run.port.expect("a port");
    assert_ne!(port, default_port);
    assert!((default_port + 1..=default_port.saturating_add(100)).contains(&port));
    assert!(
        eventually(TIMEOUT, || app.run(&run.id).url.is_some()),
        "no URL announced"
    );
    assert_eq!(
        app.run(&run.id).url.as_deref(),
        Some(format!("http://localhost:{port}/").as_str())
    );
    assert!(eventually(TIMEOUT, || pid_file.exists()));
    let child = fs::read_to_string(&pid_file).expect("pid");
    assert!(alive(&child));

    app.runs
        .stop_run
        .handle(StopRunCommand {
            run_id: run.id.clone(),
        })
        .expect("stopping");

    assert!(
        eventually(TIMEOUT, || app.run(&run.id).status
            == RunStatusView::Stopped),
        "{:?}",
        app.run(&run.id)
    );
    assert!(
        eventually(TIMEOUT, || !alive(&child)),
        "the run's child outlived it"
    );
    drop(taken);
}

#[test]
fn a_run_that_exits_reports_its_code() {
    let app = start();
    // The same in `sh` and in PowerShell (Windows').
    let configuration = app.save("check", "exit 3", None).expect("saved");

    let run = app.start(&configuration.key);

    assert!(eventually(TIMEOUT, || app.run(&run.id).status == RunStatusView::Exited));
    assert_eq!(app.run(&run.id).exit_code, Some(3));
}

#[test]
fn configurations_are_detected_in_the_worktree_s_files() {
    let app = start();
    let root = app.root.path();
    fs::write(
        root.join("package.json"),
        r#"{"scripts": {"dev": "vite", "test": "vitest"}}"#,
    )
    .expect("package.json");
    fs::write(root.join("pnpm-lock.yaml"), "").expect("lockfile");
    fs::write(root.join("Makefile"), "run:\n\t./serve\n.PHONY: run\n").expect("Makefile");
    fs::write(root.join("Cargo.toml"), "[package]\nname = \"tool\"\n").expect("Cargo.toml");
    fs::create_dir_all(root.join("src/bin")).expect("src");
    fs::write(root.join("src/main.rs"), "fn main() {}").expect("main");
    fs::write(root.join("src/bin/seed.rs"), "fn main() {}").expect("bin");

    let keys: Vec<_> = app
        .configurations()
        .into_iter()
        .map(|configuration| (configuration.key, configuration.command))
        .collect();

    assert_eq!(
        keys,
        [
            ("package:dev".to_owned(), "pnpm run dev".to_owned()),
            ("package:test".to_owned(), "pnpm run test".to_owned()),
            (
                "cargo:tool/tool".to_owned(),
                "cargo run -p tool --bin tool".to_owned()
            ),
            (
                "cargo:tool/seed".to_owned(),
                "cargo run -p tool --bin seed".to_owned()
            ),
            ("make:run".to_owned(), "make run".to_owned()),
        ]
    );
}

#[test]
fn a_monorepo_s_packages_are_found_on_disk_but_not_its_dependencies() {
    let app = start();
    let root = app.root.path();
    fs::write(
        root.join("package.json"),
        r#"{"scripts": {"dev": "turbo dev"}}"#,
    )
    .expect("root");
    fs::write(root.join("pnpm-lock.yaml"), "").expect("lockfile");
    fs::write(
        root.join("pnpm-workspace.yaml"),
        "packages:\n  - 'apps/*'\n",
    )
    .expect("ws");
    for (dir, json) in [
        ("apps/web", r#"{"name": "web", "scripts": {"dev": "vite"}}"#),
        (
            "apps/node_modules",
            r#"{"name": "nm", "scripts": {"dev": "x"}}"#,
        ),
        (
            "apps/web/node_modules/dep",
            r#"{"name": "dep", "scripts": {"dev": "x"}}"#,
        ),
    ] {
        fs::create_dir_all(root.join(dir)).expect("dir");
        fs::write(root.join(dir).join("package.json"), json).expect("package.json");
    }

    let found: Vec<_> = app
        .configurations()
        .into_iter()
        .map(|configuration| (configuration.key, configuration.cwd))
        .collect();

    assert_eq!(
        found,
        [
            ("package:dev".to_owned(), String::new()),
            ("package@apps/web:dev".to_owned(), "apps/web".to_owned()),
        ]
    );
}

#[test]
fn big_manifests_hidden_folders_and_linked_folders_are_not_read() {
    let app = start();
    let root = app.root.path();
    fs::write(
        root.join("package.json"),
        r#"{"scripts": {"dev": "turbo dev"}}"#,
    )
    .expect("root");
    fs::write(root.join("pnpm-lock.yaml"), "").expect("lockfile");
    fs::write(
        root.join("pnpm-workspace.yaml"),
        "packages:\n  - 'apps/*'\n",
    )
    .expect("ws");
    let big = format!(
        r#"{{"name": "big", "scripts": {{"dev": "x"}}, "notes": "{}"}}"#,
        "x".repeat(1024 * 1024)
    );
    for (dir, json) in [
        ("apps/web", r#"{"name": "web", "scripts": {"dev": "vite"}}"#),
        (
            "apps/.cache",
            r#"{"name": "cache", "scripts": {"dev": "x"}}"#,
        ),
        (
            "elsewhere/linked",
            r#"{"name": "linked", "scripts": {"dev": "x"}}"#,
        ),
        ("apps/big", big.as_str()),
    ] {
        fs::create_dir_all(root.join(dir)).expect("dir");
        fs::write(root.join(dir).join("package.json"), json).expect("package.json");
    }
    test_support::unix::symlink(root.join("elsewhere/linked"), root.join("apps/linked"))
        .expect("symlink");

    let found: Vec<_> = app
        .configurations()
        .into_iter()
        .map(|configuration| configuration.key)
        .collect();

    assert_eq!(found, ["package:dev", "package@apps/web:dev"]);
}

#[test]
fn configurations_are_kept_across_restarts_and_not_written_to_a_newer_database() {
    let app = start();
    let saved = app.save("web", "pnpm dev", Some(5173)).expect("saved");

    let reopened = open_migrated_database(app.data.path());
    let (_terminals, runs, _host) = build(&reopened, app.data.path());
    let listed = runs
        .list_run_configurations
        .handle(ListRunConfigurationsQuery {
            project_id: app.project_id.clone(),
            worktree: None,
        })
        .expect("listed");
    assert_eq!(listed, std::slice::from_ref(&saved));
    close_database(reopened);

    let newer = reopen_newer_than_app(app.data.path());
    let (_terminals, runs, _host) = build(&newer, app.data.path());
    let refused = runs
        .save_run_configuration
        .handle(SaveRunConfigurationCommand {
            project_id: app.project_id.clone(),
            key: Some(saved.key),
            name: "renamed".to_owned(),
            command: "pnpm dev".to_owned(),
            cwd: String::new(),
            env: Vec::new(),
            port: None,
            url_pattern: None,
        });
    assert!(
        matches!(refused, Err(RunError::StorageReadOnly)),
        "{refused:?}"
    );
    close_database(newer);
}

#[test]
fn snapshots_are_saved_under_the_data_folder_and_only_they_are_read() {
    let app = start();
    let preview = app
        .runs
        .open_preview
        .handle(OpenPreviewCommand {
            worktree: Some(app.worktree()),
            run_id: None,
            url: Some("http://localhost:5173/".to_owned()),
            bounds: PreviewRectView {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            visible: true,
        })
        .expect("opened");

    let snapshot = app
        .runs
        .capture_preview
        .handle(CapturePreviewCommand {
            preview_id: preview.id,
            area: SnapshotAreaView::Visible,
        })
        .expect("captured");

    let snapshots = app.data.path().join("preview/snapshots");
    assert!(
        Path::new(&snapshot.path).starts_with(&snapshots),
        "{}",
        snapshot.path
    );
    assert_eq!(fs::read(&snapshot.path).expect("written"), PNG);
    let profile = app.host.opened.lock().unwrap()[0].profile_dir.clone();
    assert!(profile.starts_with(app.data.path().join("preview/profiles")));
    let read = |path: &str| {
        app.runs
            .read_preview_snapshot
            .handle(ReadPreviewSnapshotQuery {
                path: path.to_owned(),
            })
    };
    assert!(
        read(&snapshot.path)
            .expect("read")
            .starts_with("data:image/png;base64,")
    );
    let outside = app.root.path().join("x.png");
    fs::write(&outside, PNG).expect("outside");
    assert!(matches!(
        read(&outside.display().to_string()),
        Err(RunError::NotASnapshot(_))
    ));
    let sneaky = snapshots.join("../../x.png");
    assert!(matches!(
        read(&sneaky.display().to_string()),
        Err(RunError::NotASnapshot(_))
    ));
}

#[test]
fn annotations_for_an_unknown_session_are_not_sent() {
    let app = start();

    let sent = app
        .runs
        .send_preview_annotations
        .handle(SendPreviewAnnotationsCommand {
            session_id: sessions::SessionId::new().to_string(),
            subagent_id: None,
            worktree: None,
            annotations: vec![PreviewAnnotationView {
                image_path: None,
                url: None,
                selector: None,
                width: None,
                height: None,
                source: None,
                note: Some("hi".to_owned()),
            }],
            note: None,
        });

    assert!(
        matches!(sent, Err(RunError::SessionNotFound(_))),
        "{sent:?}"
    );
}
