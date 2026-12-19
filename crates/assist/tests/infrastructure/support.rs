use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use assist::{AssistCancellation, EngineEvent, EngineReport, EngineRun, RootTrust};
use shared::{FixedProcessEnvironment, ProcessEnvironment};
use test_support::{ScratchDir, TIMEOUT, eventually, scratch_dir};

pub fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/infrastructure/fixtures")
}

/// The fake CLI (`test_support`'s fake program in its `assist-cli` role).
pub fn fake_cli() -> PathBuf {
    test_support::fake_program_playing("assist-cli")
}

/// The search path of the login environment the fake runs with: the system's folders, where
/// the `git` it may run is.
pub fn system_path() -> String {
    test_support::system_search_path()
}

/// `folder`, then [`system_path`].
pub fn path_with(folder: &Path) -> String {
    test_support::search_path_with(folder)
}

/// One fake CLI run: the project it runs in and the folder it records itself in.
pub struct FakeRun {
    pub project: ScratchDir,
    pub record: ScratchDir,
}

impl FakeRun {
    pub fn new() -> Self {
        let project = scratch_dir();
        project.write("src/util.rs", "pub fn util() {}\n");
        Self {
            project,
            record: scratch_dir(),
        }
    }

    /// The login environment the fake runs with: it prints `scenario` (a fixture), writes
    /// `stderr` and exits with `exit`. It also holds variables of an agent session, which the
    /// CLI must not get.
    pub fn environment(
        &self,
        scenario: Option<&str>,
        stderr: &str,
        exit: i32,
    ) -> Arc<FixedProcessEnvironment> {
        self.environment_with_path(scenario, stderr, exit, &system_path())
    }

    pub fn environment_with_path(
        &self,
        scenario: Option<&str>,
        stderr: &str,
        exit: i32,
        path: &str,
    ) -> Arc<FixedProcessEnvironment> {
        let mut variables = vec![
            ("PATH".to_owned(), path.to_owned()),
            (
                "FAKE_CLI_DIR".to_owned(),
                self.record.path().display().to_string(),
            ),
            ("FAKE_CLI_STDERR".to_owned(), stderr.to_owned()),
            ("FAKE_CLI_EXIT".to_owned(), exit.to_string()),
            ("CLAUDECODE".to_owned(), "1".to_owned()),
            ("TACK_SESSION_ID".to_owned(), "a-session".to_owned()),
            ("USER_LOGIN_VARIABLE".to_owned(), "kept".to_owned()),
        ];
        if let Some(scenario) = scenario {
            variables.push((
                "FAKE_CLI_SCENARIO".to_owned(),
                fixtures().join(scenario).display().to_string(),
            ));
        }
        Arc::new(FixedProcessEnvironment::new(variables))
    }

    /// `environment` without a `PATH` variable.
    pub fn environment_without_path(
        &self,
        scenario: Option<&str>,
        stderr: &str,
        exit: i32,
    ) -> Arc<FixedProcessEnvironment> {
        let variables = self
            .environment(scenario, stderr, exit)
            .variables()
            .iter()
            .filter(|(name, _)| name != "PATH")
            .cloned()
            .collect();
        Arc::new(FixedProcessEnvironment::new(variables))
    }

    pub fn run(&self, prompt: &str, timeout: Duration) -> EngineRun {
        EngineRun {
            cwd: self.project.path().to_path_buf(),
            prompt: prompt.to_owned(),
            model: None,
            root_trust: RootTrust::Trusted {
                load_project_context: true,
            },
            timeout,
            cancellation: AssistCancellation::default(),
        }
    }

    /// What the fake recorded in `name` (empty when it did not).
    pub fn recorded(&self, name: &str) -> String {
        fs::read_to_string(self.record.path().join(name)).unwrap_or_default()
    }

    pub fn args(&self) -> Vec<String> {
        self.recorded("args").lines().map(str::to_owned).collect()
    }

    pub fn env(&self) -> Vec<String> {
        self.recorded("env").lines().map(str::to_owned).collect()
    }

    /// The pid recorded in `name` (`pid`: the CLI; `child`: what it started).
    pub fn pid(&self, name: &str) -> Option<i32> {
        self.recorded(name).trim().parse().ok()
    }

    /// Waits until the fake recorded `name`.
    pub fn wait_for(&self, name: &str) {
        assert!(
            eventually(TIMEOUT, || self.record.path().join(name).exists()),
            "the fake never wrote {name}"
        );
    }
}

/// Whether a process is still alive (a zombie waiting to be reaped is not).
pub fn alive(pid: i32) -> bool {
    u32::try_from(pid).is_ok_and(|pid| !test_support::process_is_gone(pid))
}

/// Whether a process is gone soon (a killed one may take a moment, longer on a loaded machine).
pub fn gone(pid: i32) -> bool {
    eventually(TIMEOUT, || !alive(pid))
}

/// An engine event and when it arrived.
type Timed = (Instant, EngineEvent);

/// Collects what an engine reports, with when it arrived.
#[derive(Clone, Default)]
pub struct Recorder {
    events: Arc<(Mutex<Vec<Timed>>, Condvar)>,
}

impl Recorder {
    pub fn report(&self) -> EngineReport {
        let events = self.events.clone();
        Arc::new(move |event| {
            let (list, signal) = &*events;
            list.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((Instant::now(), event));
            signal.notify_all();
        })
    }

    /// Every event once the final one arrived (fails after `TIMEOUT`).
    pub fn until_final(&self) -> Vec<Timed> {
        let (list, signal) = &*self.events;
        let deadline = Instant::now() + TIMEOUT;
        let mut events = list.lock().unwrap_or_else(PoisonError::into_inner);
        while !events.iter().any(|(_, event)| event.is_final()) {
            let left = deadline.saturating_duration_since(Instant::now());
            assert!(!left.is_zero(), "no final event: {events:?}");
            events = signal
                .wait_timeout(events, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        events.clone()
    }

    pub fn events(&self) -> Vec<EngineEvent> {
        self.until_final()
            .into_iter()
            .map(|(_, event)| event)
            .collect()
    }

    /// The final event.
    pub fn last(&self) -> EngineEvent {
        self.events().pop().expect("a final event")
    }
}
