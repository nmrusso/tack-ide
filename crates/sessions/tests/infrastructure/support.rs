use std::sync::{Arc, Mutex};
use std::time::Duration;

use projects::OpenProjectCommand;
use projects::wiring::ProjectHandlers;
use providers::ActivityHook;
use providers::wiring::{
    ProviderHandlers, ProviderPorts, binary_locator, claude_conversation_locator,
    codex_session_locator,
};
use sessions::wiring::{SessionHandlers, SessionOutputTracking, SessionPorts};
use sessions::{ActivityTimings, InterruptSessionsCommand, SessionEvent, SessionOutput};
use shared::{EventSubscription, FixedProcessEnvironment, SystemClock};
use terminals::KillAllTerminalsCommand;
use terminals::wiring::TerminalHandlers;
use test_support::{
    ScratchDir, TIMEOUT, eventually_some, open_migrated_database, scratch_dir, wait_for_event,
};

/// The variable of the user's home folder, as Claude finds it.
const HOME: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

/// The user's home folder of the app whose CLIs are in `bin`: the app looks for Claude's
/// conversations in its `.claude`, which a test creates.
fn claude_home(bin: &ScratchDir) -> std::path::PathBuf {
    bin.path().join("home")
}

/// Everything a terminal printed, as text.
#[derive(Default)]
pub struct CollectedOutput {
    bytes: Mutex<Vec<u8>>,
}

impl CollectedOutput {
    /// What was printed, without the terminal's escape sequences (ConPTY, on Windows, adds its
    /// own around what a program prints).
    pub fn text(&self) -> String {
        test_support::without_escape_sequences(&String::from_utf8_lossy(
            &self.bytes.lock().expect("lock"),
        ))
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
    /// What sessions report their activity through (`None`: no hooks).
    hook: Option<ActivityHook>,
}

impl App {
    /// `claude` prints where it runs, its arguments and its session id, then exits with 7.
    pub fn start() -> Self {
        Self::start_with("claude-session", ActivityTimings::default())
    }

    /// `claude` is `test_support`'s fake program playing `claude_role`; `codex` writes its
    /// rollout file as Codex does, prints its pid and arguments and runs until killed; sessions
    /// use `timings`.
    pub fn start_with(claude_role: &str, timings: ActivityTimings) -> Self {
        let bin = scratch_dir();
        test_support::fake_program(bin.path(), "claude", claude_role);
        test_support::fake_program(bin.path(), "codex", "codex-session");
        let root = scratch_dir();
        let data = scratch_dir();
        Self::build(
            Arc::new(bin),
            Arc::new(root),
            Arc::new(data),
            None,
            (timings, None),
        )
    }

    /// The CLIs are what `bin` holds; sessions are planned with `hook`.
    pub fn start_in(bin: ScratchDir, hook: ActivityHook) -> Self {
        Self::build(
            Arc::new(bin),
            Arc::new(scratch_dir()),
            Arc::new(scratch_dir()),
            None,
            (ActivityTimings::default(), Some(hook)),
        )
    }

    /// The user has Claude's folder, with no conversation in it.
    pub fn has_no_conversations(&self) {
        std::fs::create_dir_all(claude_home(&self.bin).join(".claude").join("projects"))
            .expect("Claude's folder");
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
            (self.timings, self.hook.clone()),
        )
    }

    fn build(
        bin: Arc<ScratchDir>,
        root: Arc<ScratchDir>,
        data: Arc<ScratchDir>,
        project_id: Option<String>,
        (timings, hook): (ActivityTimings, Option<ActivityHook>),
    ) -> Self {
        let database = open_migrated_database(data.path());

        let clock = Arc::new(SystemClock);

        let projects = ProjectHandlers::new(database.pool().clone(), clock.clone());
        let providers = ProviderHandlers::build(ProviderPorts {
            sessions: codex_session_locator(bin.path().join("codex-sessions"), TIMEOUT),
            conversations: claude_conversation_locator(Arc::new(FixedProcessEnvironment::new(
                vec![(HOME.to_owned(), claude_home(&bin).display().to_string())],
            ))),
            hook: hook.clone(),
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
            hook,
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
    test_support::process_is_gone(pid)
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
