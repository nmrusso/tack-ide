//! `ProjectOpened` / `ProjectClosed` → `SyncWorktreeWatches`: the sync runs git and the
//! watcher (it may block), so it runs on the blocking pool. Checked on a single-threaded
//! runtime: had a sync run on its only worker, nothing else could run while it waits.

use std::path::{Path, PathBuf};
use std::sync::mpsc as std_mpsc;
use std::sync::{Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

use projects::wiring::{ProjectHandlers, ProjectPorts, ProjectStore};
use projects::{
    DirectoryInspector, ProjectClosed, ProjectError, ProjectGit, ProjectId, ProjectOpened,
    ProjectRoot, ProjectWorktree, WorktreeChangeListener, WorktreeName, WorktreeWatcher,
};
use shared::{BroadcastEventBus, EventBus, FixedClock, Timestamp};
use tokio::sync::mpsc;

const PATIENCE: Duration = Duration::from_secs(5);

/// Every folder is missing (no project opens: the syncs have nothing to watch).
struct NoFolders;

impl DirectoryInspector for NoFolders {
    fn canonical_directory(&self, path: &Path) -> Result<PathBuf, ProjectError> {
        Err(ProjectError::PathNotFound(path.display().to_string()))
    }

    fn is_link(&self, _path: &Path) -> Result<bool, ProjectError> {
        Ok(false)
    }
}

/// No repository anywhere.
struct NoGit;

impl ProjectGit for NoGit {
    fn repository_of(&self, _root: &Path) -> Result<Option<PathBuf>, ProjectError> {
        Ok(None)
    }

    fn worktrees(&self, _root: &Path) -> Result<Vec<ProjectWorktree>, ProjectError> {
        Ok(Vec::new())
    }

    fn branch_exists(&self, _root: &Path, _name: &WorktreeName) -> Result<bool, ProjectError> {
        Ok(false)
    }

    fn add_worktree(
        &self,
        _root: &Path,
        _path: &Path,
        _name: &WorktreeName,
    ) -> Result<(), ProjectError> {
        Ok(())
    }
}

/// What one call of `watched` (the first thing a sync asks) saw: the thread it ran on and
/// whether the test answered it before `PATIENCE` ran out.
#[derive(Debug)]
struct Asked {
    thread: ThreadId,
    answered: bool,
}

/// A watcher whose `watched` blocks until the test answers it (one answer per call).
struct SlowWatcher {
    answers: Mutex<std_mpsc::Receiver<()>>,
    asked: mpsc::UnboundedSender<Asked>,
}

impl WorktreeWatcher for SlowWatcher {
    fn watch(
        &self,
        _project_id: ProjectId,
        _repository: &Path,
        _listener: Arc<dyn WorktreeChangeListener>,
    ) -> Result<(), ProjectError> {
        Ok(())
    }

    fn unwatch(&self, _project_id: ProjectId) {}

    fn watched(&self) -> Vec<ProjectId> {
        let answered = self
            .answers
            .lock()
            .expect("lock")
            .recv_timeout(PATIENCE)
            .is_ok();
        self.asked
            .send(Asked {
                thread: thread::current().id(),
                answered,
            })
            .ok();
        Vec::new()
    }
}

struct Fixture {
    handlers: ProjectHandlers,
    opened: Arc<BroadcastEventBus<ProjectOpened>>,
    closed: Arc<BroadcastEventBus<ProjectClosed>>,
    answer: std_mpsc::Sender<()>,
    asked: mpsc::UnboundedReceiver<Asked>,
}

fn fixture() -> Fixture {
    let (answer, answers) = std_mpsc::channel();
    let (asked_by, asked) = mpsc::unbounded_channel();
    let opened = Arc::new(BroadcastEventBus::<ProjectOpened>::default());
    let closed = Arc::new(BroadcastEventBus::<ProjectClosed>::default());
    let handlers = ProjectHandlers::build(ProjectPorts {
        projects: ProjectStore::in_memory(),
        inspector: Arc::new(NoFolders),
        git: Arc::new(NoGit),
        watcher: Arc::new(SlowWatcher {
            answers: Mutex::new(answers),
            asked: asked_by,
        }),
        clock: Arc::new(FixedClock::new(Timestamp::from_millis(1_000))),
        opened: opened.clone(),
        closed: closed.clone(),
    });
    Fixture {
        handlers,
        opened,
        closed,
        answer,
        asked,
    }
}

fn opened_event() -> ProjectOpened {
    ProjectOpened {
        project_id: ProjectId::new(),
        root: ProjectRoot::new("/work/app").expect("absolute"),
        name: "app".to_owned(),
    }
}

/// The next sync's report.
async fn next_sync(asked: &mut mpsc::UnboundedReceiver<Asked>) -> Asked {
    tokio::time::timeout(PATIENCE, asked.recv())
        .await
        .expect("a sync ran")
        .expect("the watcher is alive")
}

#[tokio::test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
async fn the_startup_sync_and_each_opened_project_sync_off_the_async_worker() {
    let mut fixture = fixture();
    let worker = thread::current().id();
    let mut also_listening = fixture.opened.subscribe();

    fixture
        .handlers
        .start_worktree_watching()
        .expect("started on this runtime");
    fixture.opened.publish(opened_event());

    // The startup sync is blocked in the watcher meanwhile: another subscriber of the same
    // event still gets it, because the async worker is free.
    tokio::time::timeout(PATIENCE, also_listening.recv())
        .await
        .expect("the async worker is not blocked by a sync")
        .expect("open bus");
    for _ in 0..2 {
        fixture.answer.send(()).expect("the watcher waits");
    }
    for _ in 0..2 {
        let sync = next_sync(&mut fixture.asked).await;
        assert!(sync.answered, "a sync blocked the async worker");
        assert_ne!(sync.thread, worker);
    }
}

#[tokio::test]
async fn a_closed_project_syncs_off_the_async_worker() {
    let mut fixture = fixture();
    let worker = thread::current().id();
    fixture
        .handlers
        .start_worktree_watching()
        .expect("started on this runtime");
    fixture.answer.send(()).expect("the watcher waits");
    next_sync(&mut fixture.asked).await;

    fixture.closed.publish(ProjectClosed {
        project_id: ProjectId::new(),
    });
    tokio::time::sleep(Duration::from_millis(20)).await;
    fixture.answer.send(()).expect("the watcher waits");
    let sync = next_sync(&mut fixture.asked).await;

    assert!(sync.answered, "the sync blocked the async worker");
    assert_ne!(sync.thread, worker);
}

#[test]
fn starting_outside_an_async_runtime_is_refused() {
    let fixture = fixture();
    assert!(fixture.handlers.start_worktree_watching().is_err());
}
