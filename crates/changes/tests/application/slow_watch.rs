//! Starting a worktree's watch (registering inotify watches over its git dirs) may be slow: it
//! runs without the followed worktrees locked, and a worktree unfollowed meanwhile is not left
//! watched.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use changes::wiring::{ChangesHandlers, ChangesPorts, FakeGit};
use changes::{
    ChangesError, ChangesUpdated, FollowChangesCommand, GitLocation, GitStateListener,
    GitStateWatcher, NoteWorkingTreeChangeCommand, UnfollowAllChangesCommand,
};
use shared::BroadcastEventBus;
use test_support::abs_path;

use crate::fakes::{feature_root, main_root};

/// The watcher's side of a held `watch`: the root, then it signals `entered` and waits on
/// `release`.
struct HeldWatch {
    root: PathBuf,
    entered: Sender<()>,
    release: Receiver<()>,
}

/// A watcher whose watch of one root blocks until released.
#[derive(Default)]
struct SlowWatcher {
    /// The root whose next `watch` blocks.
    held: Mutex<Option<HeldWatch>>,
    /// The roots watched now.
    watching: Mutex<Vec<PathBuf>>,
    /// Working-tree changes noted, in order.
    noted: Mutex<Vec<PathBuf>>,
}

/// The test's side of a held `watch`.
struct WatchHold {
    entered: Receiver<()>,
    release: Sender<()>,
}

impl SlowWatcher {
    fn hold_watch(&self, root: &str) -> WatchHold {
        let (entered_tx, entered) = mpsc::channel();
        let (release, release_rx) = mpsc::channel();
        *self.held.lock().expect("lock") = Some(HeldWatch {
            root: PathBuf::from(root),
            entered: entered_tx,
            release: release_rx,
        });
        WatchHold { entered, release }
    }

    fn watching(&self) -> Vec<PathBuf> {
        self.watching.lock().expect("lock").clone()
    }
}

impl GitStateWatcher for SlowWatcher {
    fn watch(
        &self,
        location: &GitLocation,
        _listener: Arc<dyn GitStateListener>,
    ) -> Result<(), ChangesError> {
        let held = {
            let mut held = self.held.lock().expect("lock");
            match held.take() {
                Some(hold) if hold.root == location.root => Some(hold),
                other => {
                    *held = other;
                    None
                }
            }
        };
        if let Some(hold) = held {
            hold.entered.send(()).ok();
            hold.release.recv_timeout(Duration::from_secs(5)).ok();
        }
        let mut watching = self.watching.lock().expect("lock");
        watching.retain(|root| root != &location.root);
        watching.push(location.root.clone());
        Ok(())
    }

    fn unwatch(&self, root: &Path) {
        self.watching
            .lock()
            .expect("lock")
            .retain(|watched| watched != root);
    }

    fn working_tree_changed(&self, root: &Path) {
        self.noted.lock().expect("lock").push(root.to_path_buf());
    }
}

struct Fixture {
    watcher: Arc<SlowWatcher>,
    handlers: ChangesHandlers,
}

fn fixture() -> Fixture {
    let git = Arc::new(FakeGit::default());
    git.worktree(main_root(), Some("main"), Some("h1"));
    git.worktree(feature_root(), Some("feature"), Some("h1"));
    let watcher = Arc::new(SlowWatcher::default());
    let handlers = ChangesHandlers::build(ChangesPorts {
        git,
        watcher: watcher.clone(),
        updated: Arc::new(BroadcastEventBus::<ChangesUpdated>::default()),
    });
    Fixture { watcher, handlers }
}

fn follow_in_background(
    fixture: &Fixture,
    root: &str,
) -> thread::JoinHandle<Result<(), ChangesError>> {
    let follow_changes = fixture.handlers.follow_changes.clone();
    let root = PathBuf::from(root);
    thread::spawn(move || follow_changes.handle(FollowChangesCommand { root }))
}

#[test]
fn a_watch_slow_to_start_does_not_hold_up_the_changes_of_another_worktree() {
    let fixture = fixture();
    fixture
        .handlers
        .follow_changes
        .handle(FollowChangesCommand {
            root: PathBuf::from(feature_root()),
        })
        .expect("followed");
    let hold = fixture.watcher.hold_watch(main_root());
    let following = follow_in_background(&fixture, main_root());
    hold.entered
        .recv_timeout(Duration::from_secs(5))
        .expect("the watch started");

    let (noted_tx, noted) = mpsc::channel();
    {
        let note_working_tree_change = fixture.handlers.note_working_tree_change.clone();
        thread::spawn(move || {
            note_working_tree_change.handle(NoteWorkingTreeChangeCommand {
                root: PathBuf::from(feature_root()),
                paths: vec![abs_path("/work/app-feature/a.rs")],
            });
            noted_tx.send(()).ok();
        });
    }
    let processed = noted.recv_timeout(Duration::from_secs(2));
    hold.release.send(()).ok();

    assert!(
        processed.is_ok(),
        "the note waited for the other worktree's watch to start"
    );
    following.join().expect("follow thread").expect("followed");
    assert_eq!(
        *fixture.watcher.noted.lock().expect("lock"),
        [PathBuf::from(feature_root())]
    );
    assert_eq!(
        fixture.watcher.watching(),
        [PathBuf::from(feature_root()), PathBuf::from(main_root())]
    );
}

#[test]
fn a_worktree_unfollowed_while_its_watch_starts_is_not_left_watched() {
    let fixture = fixture();
    let hold = fixture.watcher.hold_watch(main_root());
    let following = follow_in_background(&fixture, main_root());
    hold.entered
        .recv_timeout(Duration::from_secs(5))
        .expect("the watch started");

    let (unfollowed_tx, unfollowed) = mpsc::channel();
    {
        let unfollow_all_changes = fixture.handlers.unfollow_all_changes.clone();
        thread::spawn(move || {
            let count = unfollow_all_changes.handle(UnfollowAllChangesCommand);
            unfollowed_tx.send(count).ok();
        });
    }
    let unfollowed = unfollowed.recv_timeout(Duration::from_secs(2));
    hold.release.send(()).ok();
    following.join().expect("follow thread").expect("followed");

    assert_eq!(
        unfollowed.ok(),
        Some(1),
        "unfollowing waited for the watch to start"
    );
    assert!(
        fixture.watcher.watching().is_empty(),
        "a worktree no longer followed is still watched"
    );
}
