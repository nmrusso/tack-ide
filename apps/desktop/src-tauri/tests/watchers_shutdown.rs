//! No watcher outlives the app: when the event loop ends (`RunEvent::Exit`), the run-event
//! handler stops the Files module's root watchers, the Workflows module's artifact watchers and
//! the Catalog module's folder watchers (and the subagent transcript watches); the entry watcher
//! they share leaves no thread behind. Driven on Tauri's mock runtime.
//!
//! A test binary of its own (not in `app/`): these tests count this process's threads by name,
//! which other tests' watchers and jobs would add to.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use catalog::wiring::{CatalogHandlers, CatalogHomes};
use catalog::{UnwatchAllCatalogsCommand, WatchCatalogCommand};
use files::wiring::FileHandlers;
use files::{EntryWatcher, UnwatchAllRootsCommand, WatchRootCommand};
use projects::wiring::ProjectHandlers;
use shared::{BroadcastEventBus, FixedProcessEnvironment, SessionId, SystemClock};
use tack_ide_lib::app_state::AppState;
use tack_ide_lib::shutdown::on_run_event;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};
use terminals::wiring::TerminalHandlers;
use test_support::{TIMEOUT, eventually, git, open_migrated_database, scratch_dir};
use workflows::wiring::WorkflowHandlers;
use workflows::{UnwatchAllArtifactsCommand, WatchArtifactsCommand};

/// The thread of the entry watcher the Workflows and Catalog modules share.
const ENTRY_THREAD: &str = "tack-entries";

/// The tests that follow entries run one at a time: they count the entry watcher's threads.
static FOLLOWING_ENTRIES: Mutex<()> = Mutex::new(());

fn following_entries() -> MutexGuard<'static, ()> {
    FOLLOWING_ENTRIES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Terminals as the app builds them (`TerminalHandlers::new`), in this process's environment.
fn terminal_handlers() -> TerminalHandlers {
    TerminalHandlers::new(
        Arc::new(FixedProcessEnvironment::new(std::env::vars().collect())),
        &settings::wiring::SettingsHandlers::in_memory(),
    )
}

/// The app, the Workflows module's database in `data`.
fn app(data: &Path) -> App<MockRuntime> {
    app_sharing(data, files::wiring::entry_watcher())
}

/// The app with the Workflows module following its entries through `entries`, its database in
/// `data`.
fn app_sharing(data: &Path, entries: Arc<dyn EntryWatcher>) -> App<MockRuntime> {
    let app = mock_builder()
        .manage(AppState::new())
        // `run()` always manages the terminals; the exit handler stops them first.
        .manage(terminal_handlers())
        .manage(FileHandlers::new())
        .manage(workflow_handlers(data, entries))
        .build(mock_context(noop_assets()))
        .expect("mock app builds");
    WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
        .build()
        .expect("mock webview builds");
    app
}

/// The Workflows module as the app builds it, its database in `data`.
fn workflow_handlers(data: &Path, entries: Arc<dyn EntryWatcher>) -> WorkflowHandlers {
    let database = open_migrated_database(data);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    WorkflowHandlers::new(database.pool().clone(), projects, entries)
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

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts threads in /proc, Linux only"
)]
#[test]
fn closing_the_app_stops_the_catalog_watchers_and_the_shared_entry_watch() {
    let _one_at_a_time = following_entries();
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let home = root.join("home");
    fs::create_dir_all(home.join(".claude/skills")).expect("fake home");
    // As the app builds them: one entry watcher for both modules.
    let entries = files::wiring::entry_watcher();
    let data = scratch_dir();
    let app = app_sharing(data.path(), entries.clone());
    // A fake home: the user's own folders are never touched by tests.
    app.manage(CatalogHandlers::new(
        entries,
        CatalogHomes {
            claude: home.join(".claude"),
            codex: home.join(".codex"),
        },
    ));
    let catalog = app.state::<CatalogHandlers>();
    catalog
        .watch_catalog
        .handle(WatchCatalogCommand {
            root: Some(root.display().to_string()),
        })
        .expect("watching the catalog");
    // The same working tree for the Artifacts panel.
    app.state::<WorkflowHandlers>()
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: root.display().to_string(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("watching the artifacts");
    let unwatch_catalogs = catalog.unwatch_all_catalogs.clone();
    assert!(
        eventually(TIMEOUT, || threads_named(ENTRY_THREAD) == 1),
        "the modules share one entry watcher thread"
    );

    close_the_app(app);

    assert_eq!(
        unwatch_catalogs.handle(UnwatchAllCatalogsCommand),
        0,
        "catalog folders were still watched after the exit"
    );
    // A stopped thread leaves `/proc` a moment after it ends.
    assert!(
        eventually(TIMEOUT, || threads_named(ENTRY_THREAD) == 0),
        "the entry watcher's thread outlived the exit"
    );
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts threads in /proc, Linux only"
)]
#[test]
fn closing_the_app_stops_the_files_and_artifacts_watchers() {
    let _one_at_a_time = following_entries();
    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let data = scratch_dir();
    let app = app(data.path());
    let files = app.state::<FileHandlers>();
    files
        .watch_root
        .handle(WatchRootCommand {
            root: root.display().to_string(),
        })
        .expect("watching the root");
    let workflows = app.state::<WorkflowHandlers>();
    workflows
        .watch_artifacts
        .handle(WatchArtifactsCommand {
            root: root.display().to_string(),
            branch: Some("main".to_owned()),
            session_name: None,
            feature: None,
            ticket: None,
        })
        .expect("watching the artifacts");
    // Kept to ask, after the exit, whether anything was still watched.
    let unwatch_roots = files.unwatch_all_roots.clone();
    let unwatch_artifacts = workflows.unwatch_all_artifacts.clone();

    close_the_app(app);

    assert_eq!(
        unwatch_roots.handle(UnwatchAllRootsCommand),
        0,
        "a root was still watched after the exit"
    );
    assert_eq!(
        unwatch_artifacts.handle(UnwatchAllArtifactsCommand),
        0,
        "artifacts were still watched after the exit"
    );
    assert!(
        eventually(TIMEOUT, || threads_named(ENTRY_THREAD) == 0),
        "the entry watcher's thread outlived the exit"
    );
}

#[test]
fn closing_the_app_stops_the_projects_worktree_watchers() {
    use projects::{OpenProjectCommand, SyncWorktreeWatchesCommand, UnwatchAllWorktreesCommand};

    let scratch = scratch_dir();
    let root = scratch.path().to_path_buf();
    let project_dir = root.join("project");
    fs::create_dir_all(&project_dir).expect("project dir");
    git(&project_dir, &["init", "--quiet"]);
    let database = open_migrated_database(&root);
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    projects
        .open_project
        .handle(OpenProjectCommand {
            path: project_dir.display().to_string(),
        })
        .expect("project opened");
    projects
        .sync_worktree_watches
        .handle(SyncWorktreeWatchesCommand {});
    let unwatch_worktrees = projects.unwatch_all_worktrees.clone();
    let data = scratch_dir();
    let app = app(data.path());
    app.manage(projects);

    close_the_app(app);

    assert_eq!(
        unwatch_worktrees.handle(UnwatchAllWorktreesCommand {}),
        0,
        "a project's worktrees were still watched after the exit"
    );
    tauri::async_runtime::block_on(database.close());
}

/// Transcripts that are never written; counts how often the stall detection asked.
#[derive(Default)]
struct CountedStats(std::sync::atomic::AtomicUsize);

impl CountedStats {
    fn count(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

/// No session's worktrees are known: subagents get no active worktree.
struct NoWorktrees;

impl agents::SessionWorktrees for NoWorktrees {
    fn worktree_containing(
        &self,
        _session_id: SessionId,
        _paths: &[std::path::PathBuf],
    ) -> Option<std::path::PathBuf> {
        None
    }
}

impl agents::AgentTranscriptReader for CountedStats {
    fn read(
        &self,
        _path: &Path,
        _start: agents::TranscriptStart,
        _max_lines: u32,
    ) -> Result<agents::TranscriptPage, agents::AgentError> {
        Ok(agents::TranscriptPage::default())
    }

    fn last_write(&self, _path: &Path) -> Option<shared::Timestamp> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        None
    }

    fn launch_of(&self, _transcript: &Path) -> Option<agents::AgentLaunch> {
        None
    }

    fn finished_at(&self, _transcript: &Path) -> Option<shared::Timestamp> {
        None
    }
}

#[test]
fn closing_the_app_stops_the_subagent_stall_detection() {
    use std::time::{Duration, Instant};

    use agents::wiring::{AgentHandlers, AgentPorts, stall_thresholds, transcript_watcher};
    use agents::{AgentEvent, RecordAgentActivityCommand};
    use providers::{ClaudeHook, ClaudeHookEvent, ClaudeSubagent, ProviderActivity};

    let stats = Arc::new(CountedStats::default());
    let agents = AgentHandlers::build(AgentPorts {
        transcripts: stats.clone(),
        watcher: transcript_watcher(Duration::from_secs(1)),
        worktrees: Arc::new(NoWorktrees),
        thresholds: stall_thresholds(&settings::wiring::SettingsHandlers::in_memory()),
        clock: Arc::new(SystemClock),
        events: Arc::new(BroadcastEventBus::<AgentEvent>::default()),
    });
    // A running subagent with a transcript: every check stats it.
    agents
        .record_agent_activity
        .handle(RecordAgentActivityCommand {
            activity: providers::ActivityReported {
                session_id: SessionId::new(),
                at: shared::Timestamp::from_millis(1_800_000_000_000),
                fired: None,
                activity: ProviderActivity::Claude(ClaudeHookEvent {
                    claude_session_id: None,
                    transcript_path: Some("/nonexistent/session.jsonl".into()),
                    cwd: None,
                    hook: ClaudeHook::SubagentStart(ClaudeSubagent {
                        agent_id: "a1".to_owned(),
                        agent_type: None,
                    }),
                }),
            },
        });
    let every = Duration::from_millis(5);
    let job = agents.start_stall_detection(every).expect("job started");
    let started = Instant::now();
    while stats.count() == 0 {
        assert!(started.elapsed() < Duration::from_secs(10), "never checked");
        std::thread::sleep(every);
    }
    let data = scratch_dir();
    let app = app(data.path());
    app.manage(job);

    close_the_app(app);

    let at_exit = stats.count();
    // Many intervals: a job still running would have checked again.
    std::thread::sleep(every * 20);
    assert_eq!(
        stats.count(),
        at_exit,
        "the stall detection kept running after the exit"
    );
}

/// How many threads of this process have a name starting with `prefix` (Linux keeps 15 bytes
/// of a thread's name).
fn threads_named(prefix: &str) -> usize {
    fs::read_dir("/proc/self/task")
        .expect("this process's threads")
        .filter_map(Result::ok)
        .filter_map(|task| fs::read_to_string(task.path().join("comm")).ok())
        .filter(|name| name.trim_end().starts_with(prefix))
        .count()
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts threads in /proc, Linux only"
)]
#[test]
fn closing_the_app_stops_the_session_jobs() {
    use std::time::Duration;

    use providers::wiring::ProviderHandlers;

    use sessions::wiring::SessionHandlers;

    let scratch = scratch_dir();
    let root = scratch.path();
    let database = tauri::async_runtime::block_on(storage::Database::open(&root.join("state.db")));
    let projects = ProjectHandlers::new(database.pool().clone(), Arc::new(SystemClock));
    let providers = ProviderHandlers::new(
        Arc::new(FixedProcessEnvironment::new(vec![(
            "PATH".to_owned(),
            root.join("bin").display().to_string(),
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
        Arc::new(SystemClock),
    );
    let data = scratch_dir();
    let app = app(data.path());
    let every = Duration::from_secs(3_600);
    app.manage(
        sessions
            .start_output_tracking(every)
            .expect("output tracking started"),
    );
    app.manage(
        sessions
            .start_location_polling(every)
            .expect("location polling started"),
    );
    // A thread names itself once it runs: wait for the names rather than read them at once.
    assert!(
        eventually(TIMEOUT, || threads_named("session-output") == 1),
        "output tracking never started"
    );
    assert!(
        eventually(TIMEOUT, || threads_named("session-locat") == 1),
        "location polling never started"
    );

    close_the_app(app);

    // A stopped thread leaves `/proc` a moment after it ends.
    assert!(
        eventually(TIMEOUT, || threads_named("session-output") == 0),
        "output tracking still ran after the exit"
    );
    assert!(
        eventually(TIMEOUT, || threads_named("session-locat") == 0),
        "location polling still ran after the exit"
    );
    tauri::async_runtime::block_on(database.close());
}
