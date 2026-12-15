use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::wiring::{ProviderHandlers, ProviderPorts, binary_locator, codex_session_locator};
use sessions::wiring::{SessionHandlers, SessionOutputTracking, SessionPorts};
use sessions::{ActivityTimings, InterruptSessionsCommand, SessionEvent, SessionOutput};
use shared::{EventSubscription, FixedProcessEnvironment, SystemClock};
use terminals::KillAllTerminalsCommand;
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, eventually_some, open_migrated_database, scratch_dir, wait_for_event,
};

/// Puts the committed fixture script `fixture` in `dir` as `name` (a symlink: executing a file
/// another test thread may still hold open for writing fails with "text file busy").
fn link(dir: &ScratchDir, name: &str, fixture: &str) {
    let target = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/infrastructure/fixtures")
        .join(fixture);
    symlink(target, dir.path().join(name)).expect("fixture link");
}

/// Everything a terminal printed, as text.
#[derive(Default)]
pub struct CollectedOutput {
    bytes: Mutex<Vec<u8>>,
}

impl CollectedOutput {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes.lock().expect("lock")).into_owned()
    }

    /// Waits until a line (CR stripped) starts with `prefix`; returns the rest of it.
    pub fn wait_for_line_starting(&self, prefix: &str) -> String {
        eventually_some(TIMEOUT, || {
            self.text()
                .lines()
                .find_map(|line| line.trim_end_matches('\r').strip_prefix(prefix))
                .map(str::to_owned)
        })
        .unwrap_or_else(|| panic!("no `{prefix}` line; output:\n{}", self.text()))
    }
}

impl SessionOutput for CollectedOutput {
    fn send(&self, chunk: Vec<u8>) {
        self.bytes.lock().expect("lock").extend(chunk);
    }
}

/// The four modules wired as in the app, with providers searched only in `bin`, Codex
/// sessions discovered in `bin/codex-sessions` (where the fake `codex` writes its rollout
/// file) and a project open on `root`.
pub struct App {
    pub projects: ProjectHandlers,
    pub terminals: TerminalHandlers,
    pub sessions: SessionHandlers,
    pub events: EventSubscription<SessionEvent>,
    pub project_id: String,
    pub bin: Arc<ScratchDir>,
    pub root: Arc<ScratchDir>,
    /// The output-activity job, when a test started it (it stops with the app).
    pub output_tracking: Option<SessionOutputTracking>,
    /// Holds the database file.
    data: Arc<ScratchDir>,
    timings: ActivityTimings,
}

impl App {
    pub fn start() -> Self {
        Self::start_with("fake_claude.sh", ActivityTimings::default())
    }

    /// `claude` is the fixture script `claude_fixture`; sessions use `timings`.
    pub fn start_with(claude_fixture: &str, timings: ActivityTimings) -> Self {
        let bin = scratch_dir();
        link(&bin, "claude", claude_fixture);
        link(&bin, "codex", "fake_codex.sh");
        let root = scratch_dir();
        let data = scratch_dir();
        Self::build(Arc::new(bin), Arc::new(root), Arc::new(data), None, timings)
    }

    /// Quits this app (its live sessions interrupted, its terminals killed) and starts it again
    /// on the same database, binaries and project.
    pub fn restart(self) -> Self {
        self.sessions
            .interrupt_sessions
            .handle(InterruptSessionsCommand);
        self.terminals
            .kill_all_terminals
            .handle(KillAllTerminalsCommand);
        Self::build(
            self.bin.clone(),
            self.root.clone(),
            self.data.clone(),
            Some(self.project_id.clone()),
            self.timings,
        )
    }

    fn build(
        bin: Arc<ScratchDir>,
        root: Arc<ScratchDir>,
        data: Arc<ScratchDir>,
        project_id: Option<String>,
        timings: ActivityTimings,
    ) -> Self {
        let database = open_migrated_database(data.path());

        let clock = Arc::new(SystemClock);

        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let providers = ProviderHandlers::build(ProviderPorts {
            sessions: codex_session_locator(bin.path().join("codex-sessions"), TIMEOUT),
            ..ProviderPorts::with_defaults(binary_locator(
                Arc::new(FixedProcessEnvironment::new(vec![(
                    "PATH".to_owned(),
                    bin.path().display().to_string(),
                )])),
                Duration::from_secs(2),
            ))
        });
        let terminals = TerminalHandlers::with_shell("/bin/sh");
        let sessions = SessionHandlers::build(SessionPorts {
            timings,
            ..SessionPorts::new(
                database.pool().clone(),
                &projects,
                &providers,
                &terminals,
                &settings::wiring::SettingsHandlers::in_memory(),
                clock,
            )
        });
        let events = sessions.events().subscribe();
        {
            let _runtime = tauri::async_runtime::handle().inner().enter();
            sessions
                .start_event_handlers(terminals.exits(), projects.closed())
                .expect("event handlers started");
        }

        // On a restart the project the previous run left open is open again.
        let project_id = project_id.unwrap_or_else(|| {
            projects
                .open_project
                .handle(OpenProjectCommand {
                    path: root.path().display().to_string(),
                })
                .expect("project opened")
                .id
        });
        Self {
            projects,
            terminals,
            sessions,
            events,
            project_id,
            bin,
            root,
            output_tracking: None,
            data,
            timings,
        }
    }

    /// Waits for the first event `found` accepts.
    pub fn wait_for_event<T>(&mut self, found: impl FnMut(SessionEvent) -> Option<T>) -> T {
        wait_for_event(&mut self.events, TIMEOUT, found).expect("the event never came")
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.terminals
            .kill_all_terminals
            .handle(KillAllTerminalsCommand);
    }
}

/// Whether `pid` is gone (or a zombie waiting to be reaped).
pub fn is_gone(pid: u32) -> bool {
    match fs::read_to_string(format!("/proc/{pid}/stat")) {
        Err(_) => true,
        Ok(stat) => stat
            .rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .is_some_and(|state| matches!(state, "Z" | "X")),
    }
}

/// Every line logged, at every level.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log lock").extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// What `work` logs on this thread, at every level.
pub fn logged(work: impl FnOnce()) -> String {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    tracing::subscriber::with_default(subscriber, work);
    let bytes = captured.0.lock().expect("log lock");
    String::from_utf8_lossy(&bytes).into_owned()
}
