use std::sync::{Arc, LazyLock};

use changes::wiring::{ChangesHandlers, ChangesPorts, FakeGit, FakeGitStateWatcher};
use changes::{ChangeStatus, ChangesUpdated, FileChange, LineCounts, RepoPath};
use shared::{BroadcastEventBus, EventBus, EventSubscription};

pub const REPO: &str = FakeGit::REPO;
static MAIN: LazyLock<String> = LazyLock::new(|| test_support::abs("/work/app"));
static FEATURE: LazyLock<String> = LazyLock::new(|| test_support::abs("/work/app-feature"));

/// The main worktree: `/work/app` (`C:\work\app` on Windows).
pub fn main_root() -> &'static str {
    &MAIN
}

/// A linked worktree: `/work/app-feature` (`C:\work\app-feature` on Windows).
pub fn feature_root() -> &'static str {
    &FEATURE
}

pub struct Fixture {
    pub git: Arc<FakeGit>,
    pub watcher: Arc<FakeGitStateWatcher>,
    pub handlers: ChangesHandlers,
    pub updated: EventSubscription<ChangesUpdated>,
}

/// The module on fakes; the repository's default branch is `main`.
pub fn fixture() -> Fixture {
    let git = Arc::new(FakeGit::default());
    git.default_branch_is("main");
    let watcher = Arc::new(FakeGitStateWatcher::default());
    let bus = Arc::new(BroadcastEventBus::<ChangesUpdated>::default());
    let updated = bus.subscribe();
    let handlers = ChangesHandlers::build(ChangesPorts {
        git: git.clone(),
        watcher: watcher.clone(),
        updated: bus,
    });
    Fixture {
        git,
        watcher,
        handlers,
        updated,
    }
}

pub fn path(p: &str) -> RepoPath {
    RepoPath::new(p).expect("valid path")
}

pub fn change(status: ChangeStatus, p: &str, added: u32, removed: u32) -> FileChange {
    FileChange::new(status, path(p), None, Some(LineCounts::new(added, removed)))
}
