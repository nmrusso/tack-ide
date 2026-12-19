use std::sync::atomic::Ordering;

use files::{FilesError, UnwatchAllRootsCommand, UnwatchRootCommand, WatchRootCommand};

use test_support::abs;

use crate::fakes::{fixture, root};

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
fn watching_returns_the_canonical_root_events_will_carry() {
    let fixture = fixture();
    fixture.fs.link("/work/link", &root());

    let watched = fixture
        .handlers
        .watch_root
        .handle(watch(&abs("/work/link")))
        .expect("watching");

    assert_eq!(watched, root());
    assert_eq!(
        *fixture.watcher.calls.lock().expect("lock"),
        [format!("watch {}", root())]
    );
}

#[test]
fn the_watcher_starts_with_the_first_and_stops_with_the_last() {
    let fixture = fixture();

    fixture
        .handlers
        .watch_root
        .handle(watch(&root()))
        .expect("first");
    fixture
        .handlers
        .watch_root
        .handle(watch(&root()))
        .expect("second");
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(&root()))
        .expect("one left");
    assert_eq!(fixture.watcher.watching.lock().expect("lock").len(), 1);
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(&root()))
        .expect("last");
    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(&root()))
        .expect("nothing to do");

    assert_eq!(
        *fixture.watcher.calls.lock().expect("lock"),
        [format!("watch {}", root()), format!("unwatch {}", root())]
    );
}

#[test]
fn a_failed_watch_can_be_retried() {
    let fixture = fixture();
    fixture.watcher.fail.store(true, Ordering::SeqCst);

    assert!(matches!(
        fixture.handlers.watch_root.handle(watch(&root())),
        Err(FilesError::Watch { .. })
    ));
    fixture.watcher.fail.store(false, Ordering::SeqCst);
    fixture
        .handlers
        .watch_root
        .handle(watch(&root()))
        .expect("retried");

    assert_eq!(fixture.watcher.watching.lock().expect("lock").len(), 1);
}

#[test]
fn a_root_that_disappeared_can_still_be_unwatched() {
    let fixture = fixture();
    fixture.fs.dir("/work/gone");
    fixture
        .handlers
        .watch_root
        .handle(watch(&abs("/work/gone")))
        .expect("watching");
    fixture.fs.remove("/work/gone");

    fixture
        .handlers
        .unwatch_root
        .handle(unwatch(&abs("/work/gone")))
        .expect("unwatched");

    assert!(fixture.watcher.watching.lock().expect("lock").is_empty());
}

#[test]
fn unwatching_all_stops_every_watched_root_once_whoever_watched_it() {
    let fixture = fixture();
    fixture.fs.dir("/work/other");
    for root in [root(), root(), abs("/work/other")] {
        fixture
            .handlers
            .watch_root
            .handle(watch(&root))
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
