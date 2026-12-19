use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use files::wiring::debounced_entry_watcher;
use files::{EntryChangeListener, EntryChanges, EntrySubscriptionId, EntryWatcher};
use shared::DebounceWindows;
use test_support::{TIMEOUT, eventually, inotify_watches_on};

use crate::support::{SETTLE, Scratch, WINDOWS};

/// Every change a subscriber was told about.
#[derive(Default)]
pub struct Recorder {
    seen: Mutex<Vec<EntryChanges>>,
}

impl Recorder {
    pub fn paths(&self) -> BTreeSet<String> {
        self.seen
            .lock()
            .expect("lock")
            .iter()
            .flat_map(|changes| changes.paths().iter().cloned())
            .collect()
    }

    pub fn saw(&self, path: &str) -> bool {
        self.paths().contains(path)
    }
}

impl EntryChangeListener for Recorder {
    fn changed(&self, changes: &EntryChanges) {
        self.seen.lock().expect("lock").push(changes.clone());
    }
}

fn entries(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

pub fn subscribe(
    watcher: &dyn EntryWatcher,
    root: &Path,
    names: &[&str],
) -> (EntrySubscriptionId, Arc<Recorder>) {
    let recorder = Arc::new(Recorder::default());
    let id = watcher
        .subscribe(root, &entries(names), recorder.clone())
        .expect("subscribed");
    (id, recorder)
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn two_subscribers_of_one_folder_share_its_watch_and_hear_only_their_entries() {
    let scratch = Scratch::new();
    scratch.write("artifacts/old.md", "a");
    scratch.write("catalog/old.md", "c");
    // The same folder reached another way: one canonical root.
    test_support::unix::symlink(scratch.root(), scratch.path().join("link")).expect("symlink");
    let watcher = debounced_entry_watcher(WINDOWS);
    let (_artifacts, artifacts) = subscribe(watcher.as_ref(), &scratch.root(), &["artifacts"]);
    let (_catalog, catalog) =
        subscribe(watcher.as_ref(), &scratch.path().join("link"), &["catalog"]);

    assert_eq!(
        inotify_watches_on(&scratch.root()),
        1,
        "one watch on the folder"
    );
    assert_eq!(inotify_watches_on(&scratch.root().join("artifacts")), 1);
    assert_eq!(inotify_watches_on(&scratch.root().join("catalog")), 1);

    scratch.write("artifacts/PLAN.md", "- [ ] T1");
    scratch.write("catalog/SKILL.md", "skill");
    scratch.write("README.md", "top");
    assert!(
        eventually(TIMEOUT, || {
            artifacts.saw("artifacts/PLAN.md")
                && artifacts.saw("README.md")
                && catalog.saw("catalog/SKILL.md")
                && catalog.saw("README.md")
        }),
        "artifacts: {:?}, catalog: {:?}",
        artifacts.paths(),
        catalog.paths()
    );
    assert!(
        !artifacts.saw("catalog/SKILL.md"),
        "{:?}",
        artifacts.paths()
    );
    assert!(!catalog.saw("artifacts/PLAN.md"), "{:?}", catalog.paths());
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn the_watch_follows_the_subscribers_left_and_stops_with_the_last() {
    let scratch = Scratch::new();
    scratch.write("artifacts/old.md", "a");
    scratch.write("catalog/old.md", "c");
    let watcher = debounced_entry_watcher(WINDOWS);
    let (artifacts_id, _artifacts) = subscribe(watcher.as_ref(), &scratch.root(), &["artifacts"]);
    let (catalog_id, catalog) = subscribe(watcher.as_ref(), &scratch.root(), &["catalog"]);

    watcher.unsubscribe(artifacts_id);

    assert_eq!(inotify_watches_on(&scratch.root()), 1);
    assert_eq!(
        inotify_watches_on(&scratch.root().join("artifacts")),
        0,
        "nobody follows `artifacts` any more"
    );
    scratch.write("catalog/SKILL.md", "skill");
    assert!(
        eventually(TIMEOUT, || catalog.saw("catalog/SKILL.md")),
        "the subscriber left still hears: {:?}",
        catalog.paths()
    );

    watcher.unsubscribe(catalog_id);

    assert!(
        eventually(TIMEOUT, || inotify_watches_on(&scratch.root()) == 0),
        "the folder is still watched"
    );
}

#[test]
fn a_subscriber_arriving_does_not_lose_a_change_being_gathered() {
    let scratch = Scratch::new();
    scratch.write("artifacts/old.md", "a");
    scratch.write("catalog/old.md", "c");
    // A long quiet window: the second subscriber arrives while the burst is still gathering.
    let watcher = debounced_entry_watcher(DebounceWindows::new(
        Duration::from_millis(600),
        Duration::from_secs(5),
    ));
    let (_artifacts_id, artifacts) = subscribe(watcher.as_ref(), &scratch.root(), &["artifacts"]);

    scratch.write("artifacts/PLAN.md", "- [ ] T1");
    let (_catalog_id, _catalog) = subscribe(watcher.as_ref(), &scratch.root(), &["catalog"]);

    assert!(
        eventually(TIMEOUT, || artifacts.saw("artifacts/PLAN.md")),
        "{:?}",
        artifacts.paths()
    );
}

/// Subscribes to another folder and leaves it again, from inside its own `changed`: it would
/// never return if the watcher held its lock while calling it.
struct Reentrant {
    watcher: Arc<dyn EntryWatcher>,
    other: std::path::PathBuf,
    done: Mutex<mpsc::Sender<()>>,
}

impl EntryChangeListener for Reentrant {
    fn changed(&self, _changes: &EntryChanges) {
        if let Ok(id) = self
            .watcher
            .subscribe(&self.other, &[], Arc::new(Recorder::default()))
        {
            self.watcher.unsubscribe(id);
        }
        self.done.lock().expect("lock").send(()).ok();
    }
}

#[test]
fn listeners_are_called_without_the_watchers_lock() {
    let scratch = Scratch::new();
    scratch.write("artifacts/old.md", "a");
    let other = scratch.outside();
    let watcher = debounced_entry_watcher(WINDOWS);
    let (done, called) = mpsc::channel();
    watcher
        .subscribe(
            &scratch.root(),
            &entries(&["artifacts"]),
            Arc::new(Reentrant {
                watcher: watcher.clone(),
                other,
                done: Mutex::new(done),
            }),
        )
        .expect("subscribed");

    scratch.write("artifacts/PLAN.md", "- [ ] T1");

    assert!(
        called.recv_timeout(TIMEOUT).is_ok(),
        "the listener never returned"
    );
}

#[test]
fn a_folder_that_does_not_exist_is_refused() {
    let scratch = Scratch::new();
    let watcher = debounced_entry_watcher(WINDOWS);

    let subscribed = watcher.subscribe(
        &scratch.root().join("missing"),
        &entries(&["a"]),
        Arc::new(Recorder::default()),
    );

    assert!(subscribed.is_err(), "{subscribed:?}");
}

#[test]
fn nothing_is_heard_after_unsubscribing() {
    let scratch = Scratch::new();
    scratch.write("artifacts/old.md", "a");
    let watcher = debounced_entry_watcher(WINDOWS);
    let (id, artifacts) = subscribe(watcher.as_ref(), &scratch.root(), &["artifacts"]);
    watcher.unsubscribe(id);

    scratch.write("artifacts/PLAN.md", "- [ ] T1");

    assert!(
        !eventually(SETTLE, || !artifacts.paths().is_empty()),
        "{:?}",
        artifacts.paths()
    );
}
