//! No orphans: when the app's event loop ends (`RunEvent::Exit`), the composition root's
//! run-event handler kills every terminal's process tree. Driven on Tauri's mock runtime: the
//! last window closes, the loop exits, and the same handler `run()` installs runs.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]
#![expect(
    clippy::panic,
    reason = "test helpers outside `#[test]` fns fail loudly on a timeout"
)]

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use shared::{EventSubscription, FixedProcessEnvironment, SessionId};
use tack_ide_lib::app_state::AppState;
use tack_ide_lib::shutdown::on_run_event;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;
use terminals::{
    StartTerminalCommand, TerminalExited, TerminalLaunch, TerminalOutput, WriteTerminalCommand,
};
use test_support::{TIMEOUT, drain, eventually_some, next_event, process_is_gone};

#[derive(Default)]
struct Output(Mutex<Vec<u8>>);

impl TerminalOutput for Output {
    fn send(&self, chunk: Vec<u8>) {
        self.0.lock().expect("lock").extend(chunk);
    }
}

/// The shell the terminals run.
const SHELL: &str = if cfg!(windows) {
    "powershell.exe"
} else {
    "/bin/sh"
};

/// Terminals as the app builds them (`TerminalHandlers::new`), in this process's environment,
/// plain terminals running `/bin/sh` (PowerShell on Windows), the shell chosen in Settings →
/// General.
fn terminal_handlers() -> TerminalHandlers {
    let settings = settings::wiring::SettingsHandlers::in_memory();
    settings
        .update_settings
        .handle(settings::UpdateSettingsCommand {
            general: Some(settings::GeneralSettingsPatch {
                shell: Some(SHELL.to_owned()),
                ..settings::GeneralSettingsPatch::default()
            }),
            ..settings::UpdateSettingsCommand::default()
        })
        .expect("shell chosen");
    TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &settings,
    )
}

struct Fixture {
    app: App<MockRuntime>,
    exits: EventSubscription<TerminalExited>,
}

fn fixture() -> Fixture {
    let terminals = terminal_handlers();
    let exits = terminals.exits().subscribe();
    let app = mock_builder()
        .manage(AppState::new())
        .manage(terminals)
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    Fixture { app, exits }
}

/// Spawns the shell with `sleep 300 &` in it (a long `ping` on Windows); returns (terminal id,
/// shell pid, job pid).
fn shell_with_background_job(app: &App<MockRuntime>) -> (String, u32, u32) {
    let terminals = app.state::<TerminalHandlers>();
    let output = Arc::new(Output::default());
    let id = terminals
        .start_terminal
        .handle(
            StartTerminalCommand {
                session_id: SessionId::new(),
                cwd: std::env::temp_dir().display().to_string(),
                cols: 80,
                rows: 24,
                launch: TerminalLaunch::DefaultShell,
            },
            output.clone(),
        )
        .expect("spawned")
        .id;
    if cfg!(windows) {
        write(
            app,
            &id,
            "$p = Start-Process -FilePath ping.exe -ArgumentList '-n','300','127.0.0.1' -NoNewWindow -PassThru\r",
        );
        write(app, &id, "Write-Output (\"PIDS {0} {1}\" -f $PID, $p.Id)\r");
    } else {
        write(app, &id, "sleep 300 &\recho PIDS $$ $!\r");
    }
    let text = || {
        test_support::without_escape_sequences(&String::from_utf8_lossy(
            &output.0.lock().expect("lock"),
        ))
    };
    let (shell, job) = eventually_some(TIMEOUT, || {
        text().lines().find_map(|line| {
            let (_, pids) = line.split_once("PIDS ")?;
            let mut words = pids.split_whitespace();
            Some((
                words.next()?.parse::<u32>().ok()?,
                words.next()?.parse::<u32>().ok()?,
            ))
        })
    })
    .unwrap_or_else(|| panic!("no pids; output:\n{}", text()));
    (id, shell, job)
}

fn write(app: &App<MockRuntime>, id: &str, data: &str) {
    app.state::<TerminalHandlers>()
        .write_terminal
        .handle(WriteTerminalCommand {
            terminal_id: id.to_owned(),
            data: data.to_owned(),
        })
        .expect("written");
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

#[test]
fn closing_the_app_kills_every_shell_and_its_background_jobs() {
    let fixture = fixture();
    let (_, shell, job) = shell_with_background_job(&fixture.app);
    assert!(is_alive(shell) && is_alive(job));

    close_the_app(fixture.app);

    assert!(!is_alive(shell), "the shell outlived the app");
    assert!(!is_alive(job), "the background job outlived the app");
}

#[test]
fn a_job_left_by_a_shell_that_exited_before_the_app_closed_is_gone() {
    let mut fixture = fixture();
    let (id, _, job) = shell_with_background_job(&fixture.app);

    write(&fixture.app, &id, "exit\r");
    next_event(&mut fixture.exits, TIMEOUT).expect("the shell exits");
    close_the_app(fixture.app);

    assert!(
        !is_alive(job),
        "the background job outlived its shell and the app"
    );
}

#[test]
fn the_exit_event_publishes_that_the_app_is_exiting() {
    let fixture = fixture();
    let mut lifecycle = fixture.app.state::<AppState>().lifecycle_events.subscribe();

    close_the_app(fixture.app);

    assert!(drain(&mut lifecycle).iter().any(|event| matches!(
        event,
        tack_ide_lib::app_lifecycle_event::AppLifecycleEvent::Exiting { .. }
    )));
}

mod sessions_on_exit {
    //! Quitting leaves sessions open and restorable: they are saved `interrupted` before their
    //! terminals are killed, and the exits those kills cause do not turn them `exited`.

    use projects::OpenProjectCommand;
    use projects::wiring::ProjectHandlers;
    use providers::ProviderKindView;
    use providers::wiring::ProviderHandlers;
    use sessions::wiring::SessionHandlers;
    use sessions::{CreateSessionCommand, SessionOutput};
    use shared::SystemClock;
    use test_support::{ScratchDir, close_database, open_migrated_database, scratch_dir};

    use super::*;

    struct NoOutput;

    impl SessionOutput for NoOutput {
        fn send(&self, _chunk: Vec<u8>) {}
    }

    /// A scratch dir with a `project` folder and a fake `claude` in `bin`.
    fn sessions_scratch() -> ScratchDir {
        let scratch = scratch_dir();
        scratch.folder("project");
        // Prints its arguments, then waits until it is killed.
        test_support::fake_program(&scratch.folder("bin"), "claude", "claude-args");
        scratch
    }

    /// The app wired as in `run()` on `scratch`, with a running Claude session; returns the app
    /// and the session id. The database is not managed, so nothing closes it on exit and a late
    /// exit report would still be saved.
    fn app_with_a_running_session(scratch: &ScratchDir) -> (App<MockRuntime>, String) {
        let database = open_migrated_database(scratch.path());
        let clock = Arc::new(SystemClock);
        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let providers = ProviderHandlers::new(
            Arc::new(FixedProcessEnvironment::new(vec![(
                "PATH".to_owned(),
                scratch.path().join("bin").display().to_string(),
            )])),
            None,
            None,
        );
        let terminals = terminal_handlers();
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
        let project = projects
            .open_project
            .handle(OpenProjectCommand {
                path: scratch.path().join("project").display().to_string(),
            })
            .expect("project opened");
        let session = sessions
            .create_session
            .handle(
                CreateSessionCommand {
                    project_id: project.id,
                    provider: ProviderKindView::Claude,
                    name: None,
                    worktree: None,
                    cols: 80,
                    rows: 24,
                    launch_options: None,
                },
                Arc::new(NoOutput),
            )
            .expect("created");
        let app = mock_builder()
            .manage(AppState::new())
            .manage(terminals)
            .manage(sessions)
            .build(mock_context(noop_assets()))
            .expect("mock app builds");
        WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .build()
            .expect("mock webview builds");
        (app, session.id)
    }

    fn saved_status(scratch: &ScratchDir, id: &str) -> String {
        let database = open_migrated_database(scratch.path());
        let status: String = tauri::async_runtime::block_on(
            sqlx::query_scalar("SELECT status FROM sessions WHERE id = ? AND closed_at IS NULL")
                .bind(id.to_owned())
                .fetch_one(database.pool()),
        )
        .expect("open session row");
        close_database(database);
        status
    }

    #[test]
    fn closing_the_app_saves_its_running_sessions_interrupted_not_exited() {
        let scratch = sessions_scratch();
        let (app, id) = app_with_a_running_session(&scratch);
        assert_eq!(saved_status(&scratch, &id), "running");

        close_the_app(app);
        // Give the killed terminal's exit time to reach the session (it must change nothing).
        thread::sleep(Duration::from_millis(500));

        assert_eq!(saved_status(&scratch, &id), "interrupted");
    }
}
