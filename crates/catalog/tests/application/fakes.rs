use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use catalog::wiring::{CatalogHandlers, CatalogPorts};
use catalog::{
    CatalogChangeListener, CatalogChanged, CatalogError, CatalogFile, CatalogItemKind,
    CatalogScope, CatalogSource, CatalogSources, CatalogWatcher, WatchTarget,
};
use shared::{BroadcastEventBus, EventBus, EventSubscription, KnownRoots};
use test_support::abs;

/// Definition files by working tree (`None`: the user's, plugins' and Codex's, found for every
/// root) with their texts.
#[derive(Default)]
pub struct FakeSources {
    files: Mutex<Vec<(Option<PathBuf>, CatalogFile)>>,
    texts: Mutex<HashMap<PathBuf, String>>,
    /// Paths whose read fails with this I/O error kind (and message).
    unreadable: Mutex<HashMap<PathBuf, (io::ErrorKind, String)>>,
    /// Every file read whole (`read`), in order.
    pub whole_reads: Mutex<Vec<PathBuf>>,
    /// Every file whose header only was read (`read_header`), in order.
    pub header_reads: Mutex<Vec<PathBuf>>,
}

impl FakeSources {
    pub fn add(
        &self,
        root: Option<&str>,
        kind: CatalogItemKind,
        source: CatalogSource,
        path: &str,
        name: &str,
        text: &str,
    ) {
        self.files.lock().expect("lock").push((
            root.map(PathBuf::from),
            CatalogFile {
                kind,
                source,
                path: PathBuf::from(path),
                default_name: name.to_owned(),
            },
        ));
        self.set_text(path, text);
    }

    pub fn set_text(&self, path: &str, text: &str) {
        self.texts
            .lock()
            .expect("lock")
            .insert(PathBuf::from(path), text.to_owned());
    }

    /// Reading `path` fails with an I/O error of `kind` saying `message`.
    pub fn fail_read(&self, path: &str, kind: io::ErrorKind, message: &str) {
        self.unreadable
            .lock()
            .expect("lock")
            .insert(PathBuf::from(path), (kind, message.to_owned()));
    }

    pub fn remove_text(&self, path: &str) {
        self.texts.lock().expect("lock").remove(Path::new(path));
    }
}

impl CatalogSources for FakeSources {
    fn locate(&self, root: Option<&Path>) -> Vec<CatalogFile> {
        self.files
            .lock()
            .expect("lock")
            .iter()
            .filter(|(at, _)| at.is_none() || at.as_deref() == root)
            .map(|(_, file)| file.clone())
            .collect()
    }

    fn read(&self, path: &Path) -> Result<String, CatalogError> {
        self.whole_reads
            .lock()
            .expect("lock")
            .push(path.to_path_buf());
        self.text(path)
    }

    /// The whole text: the fake's texts are short.
    fn read_header(&self, path: &Path) -> Result<String, CatalogError> {
        self.header_reads
            .lock()
            .expect("lock")
            .push(path.to_path_buf());
        self.text(path)
    }

    fn watch_targets(&self, scope: &CatalogScope) -> Vec<WatchTarget> {
        match scope {
            CatalogScope::User => vec![WatchTarget::new(abs("/home/u/.claude"), &["skills"])],
            CatalogScope::Project(root) => {
                vec![WatchTarget::new(root.join(".claude"), &["skills"])]
            }
        }
    }
}

impl FakeSources {
    fn text(&self, path: &Path) -> Result<String, CatalogError> {
        let unreadable = self.unreadable.lock().expect("lock").get(path).cloned();
        if let Some((kind, message)) = unreadable {
            return Err(CatalogError::io(path, io::Error::new(kind, message)));
        }
        self.texts
            .lock()
            .expect("lock")
            .get(path)
            .cloned()
            .ok_or_else(|| CatalogError::NotFound(path.display().to_string()))
    }
}

/// What a scope is watched with: its targets and its listener.
pub type Watched = (Vec<WatchTarget>, Arc<dyn CatalogChangeListener>);

/// Records what is watched; `fire` plays a change of a watched scope.
#[derive(Default)]
pub struct FakeWatcher {
    pub watched: Mutex<HashMap<CatalogScope, Watched>>,
}

impl FakeWatcher {
    pub fn scopes(&self) -> Vec<CatalogScope> {
        let mut scopes: Vec<_> = self.watched.lock().expect("lock").keys().cloned().collect();
        scopes.sort_by_key(|scope| scope.root().map(Path::to_path_buf));
        scopes
    }

    pub fn fire(&self, scope: &CatalogScope) {
        let listener = self.watched.lock().expect("lock")[scope].1.clone();
        listener.changed(scope);
    }
}

impl CatalogWatcher for FakeWatcher {
    fn watch(
        &self,
        scope: CatalogScope,
        targets: Vec<WatchTarget>,
        listener: Arc<dyn CatalogChangeListener>,
    ) -> Result<(), CatalogError> {
        self.watched
            .lock()
            .expect("lock")
            .insert(scope, (targets, listener));
        Ok(())
    }

    fn unwatch(&self, scope: &CatalogScope) {
        self.watched.lock().expect("lock").remove(scope);
    }

    fn unwatch_all(&self) -> usize {
        let mut watched = self.watched.lock().expect("lock");
        let count = watched.len();
        watched.clear();
        count
    }
}

/// Only the folders it was given.
pub struct FixedRoots(pub Vec<PathBuf>);

impl KnownRoots for FixedRoots {
    fn contains(&self, root: &Path) -> bool {
        self.0.iter().any(|known| known == root)
    }
}

pub struct Module {
    pub handlers: CatalogHandlers,
    pub sources: Arc<FakeSources>,
    pub watcher: Arc<FakeWatcher>,
    pub changes: EventSubscription<CatalogChanged>,
}

pub fn module() -> Module {
    let sources = Arc::new(FakeSources::default());
    let watcher = Arc::new(FakeWatcher::default());
    let bus = Arc::new(BroadcastEventBus::<CatalogChanged>::default());
    let changes = bus.subscribe();
    Module {
        handlers: CatalogHandlers::build(CatalogPorts {
            sources: sources.clone(),
            watcher: watcher.clone(),
            changes: bus,
        }),
        sources,
        watcher,
        changes,
    }
}
