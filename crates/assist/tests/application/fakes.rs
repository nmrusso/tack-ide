use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use assist::wiring::{AssistHandlers, AssistPorts};
use assist::{
    AssistEngine, AssistError, AssistFailure, AssistProgressed, AssistantDefaults,
    AssistantPreferences, EngineEvent, EngineReport, EngineRun, ProjectFiles,
};
use shared::EventSubscription;
use test_support::{FakeTrustedRoots, abs, trusting_everything};

pub static ROOT: LazyLock<String> = LazyLock::new(|| abs("/work/app"));

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// An engine that records every run and lets the test report its events.
#[derive(Default)]
pub struct FakeEngine {
    runs: Mutex<Vec<(EngineRun, EngineReport)>>,
    refuse_with: Mutex<Option<AssistError>>,
}

impl FakeEngine {
    /// The next start fails with `failure` (the CLI could not start).
    pub fn refuse(&self, failure: AssistFailure) {
        *lock(&self.refuse_with) = Some(AssistError::not_started(failure, None));
    }

    /// The next start fails with `failure`, because spawning the CLI failed with `cause`.
    pub fn refuse_because(&self, failure: AssistFailure, cause: io::Error) {
        *lock(&self.refuse_with) = Some(AssistError::not_started(failure, Some(Box::new(cause))));
    }

    pub fn runs(&self) -> Vec<EngineRun> {
        lock(&self.runs)
            .iter()
            .map(|(run, _)| run.clone())
            .collect()
    }

    pub fn last_run(&self) -> EngineRun {
        self.runs().pop().expect("a run started")
    }

    /// Reports `event` on the last run, as the engine's thread would.
    pub fn report(&self, event: EngineEvent) {
        let report = lock(&self.runs).last().expect("a run started").1.clone();
        report(event);
    }
}

impl AssistEngine for FakeEngine {
    fn start(&self, run: EngineRun, report: EngineReport) -> Result<(), AssistError> {
        let planned = lock(&self.refuse_with).take();
        if let Some(error) = planned {
            return Err(error);
        }
        lock(&self.runs).push((run, report));
        Ok(())
    }
}

/// A project under `ROOT` made of the files it was given (relative path → text); `None` text:
/// a binary file.
#[derive(Default)]
pub struct FakeFiles {
    files: Mutex<HashMap<String, Option<String>>>,
    /// Files whose read fails with an I/O error of this kind.
    unreadable: Mutex<HashMap<String, io::ErrorKind>>,
}

impl FakeFiles {
    pub fn with(files: &[(&str, &str)]) -> Self {
        let fake = Self::default();
        for (path, text) in files {
            lock(&fake.files).insert((*path).to_owned(), Some((*text).to_owned()));
        }
        fake
    }

    pub fn binary(&self, path: &str) {
        lock(&self.files).insert(path.to_owned(), None);
    }

    /// Reading `path` (which exists) fails with an I/O error of `kind`.
    pub fn unreadable(&self, path: &str, kind: io::ErrorKind) {
        lock(&self.files).insert(path.to_owned(), Some(String::new()));
        lock(&self.unreadable).insert(path.to_owned(), kind);
    }

    fn relative(root: &Path, path: &str) -> Result<String, AssistError> {
        let full = root.join(path);
        let relative = full
            .strip_prefix(root)
            .map_err(|_| AssistError::OutsideRoot(path.to_owned()))?;
        let text = relative.to_string_lossy().into_owned();
        if text.split('/').any(|part| part == "..") {
            return Err(AssistError::OutsideRoot(path.to_owned()));
        }
        Ok(text)
    }
}

impl ProjectFiles for FakeFiles {
    fn canonical_root(&self, root: &Path) -> Result<PathBuf, AssistError> {
        if root.starts_with(ROOT.as_str()) {
            Ok(root.to_path_buf())
        } else {
            Err(AssistError::NotFound(root.display().to_string()))
        }
    }

    fn file_in_root(&self, root: &Path, path: &str) -> Result<String, AssistError> {
        let relative = Self::relative(root, path)?;
        if lock(&self.files).contains_key(&relative) {
            Ok(relative)
        } else {
            Err(AssistError::NotFound(path.to_owned()))
        }
    }

    fn read_text(&self, root: &Path, path: &str, _max_bytes: u64) -> Result<String, AssistError> {
        let relative = Self::relative(root, path)?;
        let unreadable = lock(&self.unreadable).get(&relative).copied();
        if let Some(kind) = unreadable {
            return Err(AssistError::Unreadable {
                path: path.to_owned(),
                source: Box::new(io::Error::new(kind, "the disk said no")),
            });
        }
        match lock(&self.files).get(&relative) {
            Some(Some(text)) => Ok(text.clone()),
            Some(None) => Err(AssistError::UnusableMention {
                path: path.to_owned(),
                reason: "it is a binary file".to_owned(),
            }),
            None => Err(AssistError::NotFound(path.to_owned())),
        }
    }
}

/// Settings → Assistant as the test sets them.
#[derive(Default)]
pub struct FakePreferences {
    defaults: Mutex<AssistantDefaults>,
}

impl FakePreferences {
    pub fn set(&self, defaults: AssistantDefaults) {
        *lock(&self.defaults) = defaults;
    }
}

impl AssistantPreferences for FakePreferences {
    fn defaults(&self) -> AssistantDefaults {
        lock(&self.defaults).clone()
    }
}

pub struct World {
    pub handlers: AssistHandlers,
    pub claude: Arc<FakeEngine>,
    pub codex: Arc<FakeEngine>,
    pub preferences: Arc<FakePreferences>,
    /// Everything is trusted until a test revokes it (`revoke("/")`).
    pub trusted: Arc<FakeTrustedRoots>,
}

impl World {
    pub fn new() -> Self {
        Self::with_files(FakeFiles::with(&[
            ("src/lib.rs", "fn main() {}\n"),
            ("src/util.rs", "pub fn util() {}\n"),
            ("README.md", "# App\n"),
        ]))
    }

    pub fn with_files(files: FakeFiles) -> Self {
        let claude = Arc::new(FakeEngine::default());
        let codex = Arc::new(FakeEngine::default());
        let files = Arc::new(files);
        let preferences = Arc::new(FakePreferences::default());
        let trusted = trusting_everything();
        let handlers = AssistHandlers::build(AssistPorts {
            claude: claude.clone(),
            codex: codex.clone(),
            files,
            preferences: preferences.clone(),
            trusted_roots: trusted.clone(),
        });
        Self {
            handlers,
            claude,
            codex,
            preferences,
            trusted,
        }
    }

    pub fn progress(&self) -> EventSubscription<AssistProgressed> {
        self.handlers.progress().subscribe()
    }
}

pub const TWO_MINUTES: Duration = Duration::from_secs(120);
