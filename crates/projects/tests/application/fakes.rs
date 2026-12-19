use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use projects::wiring::{ProjectHandlers, ProjectPorts, ProjectStore};
use projects::{
    DirectoryInspector, OpenProjectCommand, ProjectClosed, ProjectError, ProjectGit, ProjectId,
    ProjectOpened, ProjectTrustChanged, ProjectWorktree, ProjectWorktreesChanged,
    WorktreeChangeListener, WorktreeName, WorktreeWatcher,
};
use shared::{BroadcastEventBus, EventBus, EventSubscription, FixedClock};
use test_support::{abs, abs_path, fixed_clock};

/// A filesystem made of the paths it was told about; anything else does not exist.
#[derive(Default)]
pub struct FakeDirectoryInspector {
    entries: Mutex<HashMap<PathBuf, Result<PathBuf, ProjectError>>>,
    links: Mutex<Vec<PathBuf>>,
    calls: Mutex<usize>,
}

impl FakeDirectoryInspector {
    /// `path` is a directory whose canonical form is `canonical` (both spelled the Unix way or
    /// already this system's: every path these fakes take goes through `abs`).
    pub fn directory(&self, path: &str, canonical: &str) {
        self.entries
            .lock()
            .expect("lock")
            .insert(abs_path(path), Ok(abs_path(canonical)));
    }

    /// `path` exists but is a regular file.
    pub fn file(&self, path: &str) {
        self.entries
            .lock()
            .expect("lock")
            .insert(abs_path(path), Err(ProjectError::NotADirectory(abs(path))));
    }

    /// `path` is a link to nothing (say what it resolves to with `directory`).
    pub fn link(&self, path: &str) {
        self.links.lock().expect("lock").push(abs_path(path));
    }

    pub fn calls(&self) -> usize {
        *self.calls.lock().expect("lock")
    }
}

impl DirectoryInspector for FakeDirectoryInspector {
    fn canonical_directory(&self, path: &Path) -> Result<PathBuf, ProjectError> {
        *self.calls.lock().expect("lock") += 1;
        self.entries
            .lock()
            .expect("lock")
            .get(path)
            .cloned()
            .unwrap_or_else(|| Err(ProjectError::PathNotFound(path.display().to_string())))
    }

    fn is_link(&self, path: &Path) -> Result<bool, ProjectError> {
        let links = self.links.lock().expect("lock");
        Ok(links.iter().any(|link| link == path))
    }
}

/// Repositories made of what it was told: their common git dir, worktrees and branches. Adding
/// a worktree registers it (and its branch).
#[derive(Default)]
pub struct FakeGit {
    /// Common git dir by project root.
    repositories: Mutex<HashMap<PathBuf, PathBuf>>,
    worktrees: Mutex<HashMap<PathBuf, Vec<ProjectWorktree>>>,
    branches: Mutex<Vec<String>>,
    pub added: Mutex<Vec<(PathBuf, PathBuf, String)>>,
    pub fail_next_add: Mutex<Option<ProjectError>>,
    /// Where the next worktree lands instead of the path asked for.
    pub land_next_add_in: Mutex<Option<String>>,
    /// While set, locating a repository and listing its worktrees fail (git broken or hung).
    failing: Mutex<Option<ProjectError>>,
    /// How many times git was asked about a repository (located or listed).
    asked: Mutex<usize>,
}

impl FakeGit {
    /// `root` is the main worktree (on `main`) of a repository whose common dir is `.git`.
    pub fn repository(&self, root: &str) {
        let root = abs_path(root);
        self.repositories
            .lock()
            .expect("lock")
            .insert(root.clone(), root.join(".git"));
        self.worktrees.lock().expect("lock").insert(
            root.clone(),
            vec![worktree(root.to_str().expect("utf-8"), "main", true)],
        );
        self.branches.lock().expect("lock").push("main".to_owned());
    }

    /// Another worktree of `root`'s repository, made outside the app.
    pub fn add_outside(&self, root: &str, path: &str, branch: &str) {
        self.worktrees
            .lock()
            .expect("lock")
            .entry(abs_path(root))
            .or_default()
            .push(worktree(path, branch, false));
        self.branches.lock().expect("lock").push(branch.to_owned());
    }

    pub fn branch(&self, name: &str) {
        self.branches.lock().expect("lock").push(name.to_owned());
    }

    pub fn added(&self) -> Vec<(PathBuf, PathBuf, String)> {
        self.added.lock().expect("lock").clone()
    }

    /// From now on locating and listing fail with `error` (`None`: they work again).
    pub fn fail_with(&self, error: Option<ProjectError>) {
        *self.failing.lock().expect("lock") = error;
    }

    /// How many times git was asked about a repository so far.
    pub fn asked(&self) -> usize {
        *self.asked.lock().expect("lock")
    }

    fn ask(&self) -> Result<(), ProjectError> {
        *self.asked.lock().expect("lock") += 1;
        let failing = self.failing.lock().expect("lock").clone();
        match failing {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

pub fn worktree(path: &str, branch: &str, is_main: bool) -> ProjectWorktree {
    ProjectWorktree {
        path: abs_path(path),
        branch: Some(branch.to_owned()),
        head: Some("abc123".to_owned()),
        is_main,
        locked: false,
        prunable: false,
    }
}

impl ProjectGit for FakeGit {
    fn repository_of(&self, root: &Path) -> Result<Option<PathBuf>, ProjectError> {
        self.ask()?;
        Ok(self.repositories.lock().expect("lock").get(root).cloned())
    }

    fn worktrees(&self, root: &Path) -> Result<Vec<ProjectWorktree>, ProjectError> {
        self.ask()?;
        Ok(self
            .worktrees
            .lock()
            .expect("lock")
            .get(root)
            .cloned()
            .unwrap_or_default())
    }

    fn branch_exists(&self, _root: &Path, name: &WorktreeName) -> Result<bool, ProjectError> {
        Ok(self
            .branches
            .lock()
            .expect("lock")
            .iter()
            .any(|branch| branch == name.as_str()))
    }

    fn add_worktree(
        &self,
        root: &Path,
        path: &Path,
        name: &WorktreeName,
    ) -> Result<(), ProjectError> {
        let planned = self.fail_next_add.lock().expect("lock").take();
        if let Some(error) = planned {
            return Err(error);
        }
        self.added.lock().expect("lock").push((
            root.to_path_buf(),
            path.to_path_buf(),
            name.to_string(),
        ));
        let landed = self.land_next_add_in.lock().expect("lock").take();
        self.add_outside(
            root.to_str().expect("utf-8"),
            landed
                .as_deref()
                .unwrap_or_else(|| path.to_str().expect("utf-8")),
            name.as_str(),
        );
        Ok(())
    }
}

/// A watched repository and who hears about its changes.
type Watch = (PathBuf, Arc<dyn WorktreeChangeListener>);

/// Watches nothing on disk: records what it was asked to watch; `touch` plays a change.
#[derive(Default)]
pub struct FakeWatcher {
    watches: Mutex<HashMap<ProjectId, Watch>>,
    /// `watch` blocks while held (`hold_watches` / `release_watches`).
    held: Mutex<bool>,
    /// How many `watch` calls started.
    started: Mutex<usize>,
    held_changed: Condvar,
    started_changed: Condvar,
}

impl FakeWatcher {
    /// From now on `watch` waits until `release_watches` (bounded).
    pub fn hold_watches(&self) {
        *self.held.lock().expect("lock") = true;
    }

    pub fn release_watches(&self) {
        *self.held.lock().expect("lock") = false;
        self.held_changed.notify_all();
    }

    /// Waits until a `watch` call started (bounded).
    pub fn wait_for_a_watch(&self) {
        let started = self.started.lock().expect("lock");
        let (started, _) = self
            .started_changed
            .wait_timeout_while(started, Duration::from_secs(2), |started| *started == 0)
            .expect("lock");
        assert!(*started > 0, "no watch started");
    }

    /// The common git dir each watched project is watched at.
    pub fn watching(&self) -> Vec<(ProjectId, PathBuf)> {
        self.watches
            .lock()
            .expect("lock")
            .iter()
            .map(|(id, (dir, _))| (*id, dir.clone()))
            .collect()
    }

    /// Something changed in `project_id`'s worktree registry.
    pub fn touch(&self, project_id: ProjectId) {
        let listener = self
            .watches
            .lock()
            .expect("lock")
            .get(&project_id)
            .map(|(_, listener)| listener.clone())
            .expect("watched");
        listener.worktrees_may_have_changed(project_id);
    }
}

impl WorktreeWatcher for FakeWatcher {
    fn watch(
        &self,
        project_id: ProjectId,
        repository: &Path,
        listener: Arc<dyn WorktreeChangeListener>,
    ) -> Result<(), ProjectError> {
        *self.started.lock().expect("lock") += 1;
        self.started_changed.notify_all();
        let held = self.held.lock().expect("lock");
        drop(
            self.held_changed
                .wait_timeout_while(held, Duration::from_secs(2), |held| *held)
                .expect("lock"),
        );
        self.watches
            .lock()
            .expect("lock")
            .insert(project_id, (repository.to_path_buf(), listener));
        Ok(())
    }

    fn unwatch(&self, project_id: ProjectId) {
        self.watches.lock().expect("lock").remove(&project_id);
    }

    fn watched(&self) -> Vec<ProjectId> {
        self.watches.lock().expect("lock").keys().copied().collect()
    }
}

pub struct Fixture {
    pub inspector: Arc<FakeDirectoryInspector>,
    pub git: Arc<FakeGit>,
    pub watcher: Arc<FakeWatcher>,
    pub clock: Arc<FixedClock>,
    pub handlers: ProjectHandlers,
    pub opened: EventSubscription<ProjectOpened>,
    pub closed: EventSubscription<ProjectClosed>,
    pub worktrees_changed: EventSubscription<ProjectWorktreesChanged>,
    pub trust_changed: EventSubscription<ProjectTrustChanged>,
}

pub fn fixture() -> Fixture {
    let inspector = Arc::new(FakeDirectoryInspector::default());
    let clock = fixed_clock(1_000);
    let opened_bus = Arc::new(BroadcastEventBus::<ProjectOpened>::default());
    let closed_bus = Arc::new(BroadcastEventBus::<ProjectClosed>::default());
    let opened = opened_bus.subscribe();
    let closed = closed_bus.subscribe();
    let git = Arc::new(FakeGit::default());
    let watcher = Arc::new(FakeWatcher::default());
    let handlers = ProjectHandlers::build(ProjectPorts {
        projects: ProjectStore::in_memory(),
        inspector: inspector.clone(),
        git: git.clone(),
        watcher: watcher.clone(),
        clock: clock.clone(),
        opened: opened_bus,
        closed: closed_bus,
    });
    let worktrees_changed = handlers.worktrees_changed().subscribe();
    let trust_changed = handlers.trust_changed().subscribe();
    Fixture {
        inspector,
        git,
        watcher,
        clock,
        handlers,
        opened,
        closed,
        worktrees_changed,
        trust_changed,
    }
}

pub fn open(path: &str) -> OpenProjectCommand {
    OpenProjectCommand { path: abs(path) }
}

impl Fixture {
    /// Opens the folder `root` (canonical as written) as a project; returns its id.
    pub fn open_project(&self, root: &str) -> String {
        self.inspector.directory(root, root);
        self.handlers
            .open_project
            .handle(open(root))
            .expect("opened")
            .id
    }
}
