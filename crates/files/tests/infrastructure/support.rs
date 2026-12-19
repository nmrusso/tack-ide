use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use files::wiring::FileHandlers;
use files::{FilesChanged, FilesError, SystemRevealer};
use shared::{DebounceWindows, EventSubscription, FixedProcessEnvironment};
use test_support::{ScratchDir, drain, eventually, scratch_dir};

/// A fresh directory under the system temp dir, removed on drop. Its `root/` is the tree root;
/// `outside/` sits next to it with a file the tests must never reach.
pub struct Scratch(ScratchDir);

impl Scratch {
    pub fn new() -> Self {
        let dir = scratch_dir();
        dir.folder("root");
        dir.write("outside/secret.txt", "secret");
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }

    pub fn root(&self) -> PathBuf {
        self.path().join("root")
    }

    pub fn root_str(&self) -> String {
        self.root().display().to_string()
    }

    pub fn outside(&self) -> PathBuf {
        self.path().join("outside")
    }

    /// `relative` (`/`-separated) under the root, as a string with the system's separators.
    pub fn at(&self, relative: &str) -> String {
        let mut path = self.root();
        path.extend(Path::new(relative).components());
        path.display().to_string()
    }

    /// Writes `content` to `relative` under the root, creating its folders.
    pub fn write(&self, relative: &str, content: &str) {
        let path = self.root().join(relative);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(path, content).expect("write");
    }

    pub fn read(&self, relative: &str) -> Option<String> {
        fs::read_to_string(self.root().join(relative)).ok()
    }

    pub fn exists(&self, relative: &str) -> bool {
        fs::symlink_metadata(self.root().join(relative)).is_ok()
    }

    pub fn secret_is_intact(&self) -> bool {
        fs::read_to_string(self.outside().join("secret.txt"))
            .ok()
            .as_deref()
            == Some("secret")
            && fs::read_dir(self.outside()).expect("outside").count() == 1
    }
}

#[derive(Default)]
pub struct RecordingRevealer {
    pub revealed: Mutex<Vec<PathBuf>>,
}

impl SystemRevealer for RecordingRevealer {
    fn reveal(&self, path: &Path) -> Result<(), FilesError> {
        self.revealed.lock().expect("lock").push(path.to_path_buf());
        Ok(())
    }
}

pub struct Real {
    pub handlers: FileHandlers,
    pub changes: EventSubscription<FilesChanged>,
}

/// The watcher's debounce in these tests: short, so a burst is published within milliseconds
/// (the production windows are checked on their own).
pub const WINDOWS: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(40), Duration::from_millis(200));

/// Long enough for a burst to be published under normal load, for checks that nothing (more)
/// is: a late burst on a loaded machine can only make them pass, never fail.
pub const SETTLE: Duration = Duration::from_millis(400);

/// The production adapters, except the file manager, the watcher debounced by `WINDOWS` and an
/// empty environment (no global git excludes: never the contributor's own).
pub fn real() -> Real {
    real_in(Vec::new())
}

/// Like `real`, with the environment `variables` (where the global git config and excludes are).
pub fn real_in(variables: Vec<(String, String)>) -> Real {
    let handlers = FileHandlers::with_revealer(
        Arc::new(RecordingRevealer::default()),
        WINDOWS,
        Arc::new(FixedProcessEnvironment::new(variables)),
    );
    let changes = handlers.changes().subscribe();
    Real { handlers, changes }
}

/// The empty environment the tests' adapters get.
pub fn no_environment() -> Arc<FixedProcessEnvironment> {
    Arc::new(FixedProcessEnvironment::new(Vec::new()))
}

/// Every `FilesChanged` received until `until` holds for the paths seen so far (waiting up to
/// `test_support::TIMEOUT`), one entry per event.
pub fn changes_until(
    changes: &mut EventSubscription<FilesChanged>,
    until: impl Fn(&[PathBuf]) -> bool,
) -> Vec<FilesChanged> {
    let mut events = Vec::new();
    eventually(test_support::TIMEOUT, || {
        events.extend(drain(changes));
        let paths: Vec<PathBuf> = events
            .iter()
            .flat_map(|event: &FilesChanged| event.paths.iter().cloned())
            .collect();
        until(&paths)
    });
    events
}

/// Every `FilesChanged` path received within `wait`, stopping early once `until` holds.
pub fn changed_paths(
    changes: &mut EventSubscription<FilesChanged>,
    wait: Duration,
    until: impl Fn(&[PathBuf]) -> bool,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    eventually(wait, || {
        paths.extend(drain(changes).into_iter().flat_map(|event| event.paths));
        until(&paths)
    });
    paths
}
