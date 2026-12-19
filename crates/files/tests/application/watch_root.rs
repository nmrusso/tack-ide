use std::sync::atomic::Ordering;

use files::{FilesError, UnwatchAllRootsCommand, UnwatchRootCommand, WatchRootCommand};

use crate::fakes::{ROOT, fixture};

fn watch(root: &str) -> WatchRootCommand {
    WatchRootCommand {
        root: root.to_owned(),
    }
}

fn unwatch(root: &str) -> UnwatchRootCommand {
    UnwatchRootCommand {
        root: root.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn watching_returns_the_canonical_root_events_will_carry() {
    let fixture = fixture();
    fixture.fs.link("/work/link", ROOT);

    let root = fixture
        .handlers
        .watch_root
        .handle(watch("/work/link"))
        .expect("watching");

    assert_eq!(root, ROOT);
    assert_eq!(
        *fixture.watcher.calls.lock().expect("lock"),
        [format!("watch {ROOT}")]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_watcher_starts_with_the_first_and_stops_with_the_last() {
    let fixture = fixture();

    fixture
        .handlers
        .watch_root
        .handle(watch(ROOT))
        .expect("first");
    fixture
        .handlers
        .watch_root
        .handle(watch(ROOT))
        .expect("second");
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(ROOT))
        .expect("one left");
    assert_eq!(fixture.watcher.watching.lock().expect("lock").len(), 1);
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(ROOT))
        .expect("last");
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(ROOT))
        .expect("nothing to do");

    assert_eq!(
        *fixture.watcher.calls.lock().expect("lock"),
        [format!("watch {ROOT}"), format!("unwatch {ROOT}")]
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_failed_watch_can_be_retried() {
    let fixture = fixture();
    fixture.watcher.fail.store(true, Ordering::SeqCst);

    assert!(matches!(
        fixture.handlers.watch_root.handle(watch(ROOT)),
        Err(FilesError::Watch { .. })
    ));
    fixture.watcher.fail.store(false, Ordering::SeqCst);
    fixture
        .handlers
        .watch_root
        .handle(watch(ROOT))
        .expect("retried");

    assert_eq!(fixture.watcher.watching.lock().expect("lock").len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_root_that_disappeared_can_still_be_unwatched() {
    let fixture = fixture();
    fixture.fs.dir("/work/gone");
    fixture
        .handlers
        .watch_root
        .handle(watch("/work/gone"))
        .expect("watching");
    fixture.fs.remove("/work/gone");

    fixture
        .handlers
        .unwatch_root
        .handle(unwatch("/work/gone"))
        .expect("unwatched");

    assert!(fixture.watcher.watching.lock().expect("lock").is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn unwatching_all_stops_every_watched_root_once_whoever_watched_it() {
    let fixture = fixture();
    fixture.fs.dir("/work/other");
    for root in [ROOT, ROOT, "/work/other"] {
        fixture
            .handlers
            .watch_root
            .handle(watch(root))
            .expect("watching");
    }

    let stopped = fixture
        .handlers
        .unwatch_all_roots
        .handle(UnwatchAllRootsCommand);

    assert_eq!(stopped, 2);
    assert!(fixture.watcher.watching.lock().expect("lock").is_empty());
    let unwatches = fixture
        .watcher
        .calls
        .lock()
        .expect("lock")
        .iter()
        .filter(|call| call.starts_with("unwatch"))
        .count();
    assert_eq!(unwatches, 2);
    assert_eq!(
        fixture
            .handlers
            .unwatch_all_roots
            .handle(UnwatchAllRootsCommand),
        0,
        "nothing left to stop"
    );
}
