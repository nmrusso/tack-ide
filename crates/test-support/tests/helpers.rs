//! Scratch dirs, waiting, event subscriptions, clocks and migrated databases.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use shared::{BroadcastEventBus, Clock, EventBus, Timestamp};
use storage::StorageStatus;
use test_support::{
    close_database, database_file, drain, eventually, eventually_some, fixed_clock, next_event,
    open_migrated_database, reopen_newer_than_app, scratch_dir, scratch_dir_in, wait_for_event,
};

#[test]
fn a_scratch_dir_is_canonical_empty_and_removed_on_drop() {
    let dir = scratch_dir();
    let path: PathBuf = dir.path().to_path_buf();

    assert!(path.is_dir());
    // Canonical as `dunce` gives it: without `\\?\` on Windows.
    assert_eq!(dunce::canonicalize(&path).expect("canonical"), path);
    assert_eq!(std::fs::read_dir(&path).expect("listed").count(), 0);
    drop(dir);
    assert!(!path.exists());
}

#[test]
fn scratch_dirs_are_distinct_and_can_live_under_a_chosen_folder() {
    let parent = scratch_dir();
    let first = scratch_dir_in(parent.path());
    let second = scratch_dir_in(parent.path());

    assert_ne!(first.path(), second.path());
    assert_eq!(first.path().parent(), Some(parent.path()));
}

#[test]
fn a_scratch_dir_writes_files_and_makes_folders() {
    let dir = scratch_dir();

    let file = dir.write("a/b/c.txt", "hello");
    let folder = dir.folder("d/e");

    assert_eq!(std::fs::read_to_string(&file).expect("read"), "hello");
    assert_eq!(file, dir.path().join("a/b/c.txt"));
    assert!(folder.is_dir());
}

#[test]
fn a_scratch_dir_writes_bytes_that_are_not_text() {
    let dir = scratch_dir();

    let file = dir.write("logo.png", [0x89_u8, b'P', b'N', b'G', 0xE9]);

    assert_eq!(
        std::fs::read(&file).expect("read"),
        [0x89, b'P', b'N', b'G', 0xE9]
    );
}

#[test]
fn eventually_returns_as_soon_as_the_condition_holds() {
    let calls = AtomicUsize::new(0);

    let held = eventually(Duration::from_secs(10), || {
        calls.fetch_add(1, Ordering::SeqCst) >= 2
    });

    assert!(held);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[test]
fn eventually_gives_up_after_its_timeout() {
    let started = Instant::now();

    assert!(!eventually(Duration::from_millis(50), || false));
    assert!(started.elapsed() >= Duration::from_millis(50));
}

#[test]
fn eventually_some_returns_the_first_value() {
    let calls = AtomicUsize::new(0);

    let value = eventually_some(Duration::from_secs(10), || {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        (call == 1).then_some(call)
    });

    assert_eq!(value, Some(1));
    assert_eq!(
        eventually_some::<()>(Duration::from_millis(20), || None),
        None
    );
}

#[test]
fn drain_takes_every_event_already_published() {
    let bus = BroadcastEventBus::<u32>::default();
    let mut events = bus.subscribe();
    bus.publish(1);
    bus.publish(2);

    assert_eq!(drain(&mut events), [1, 2]);
    assert_eq!(drain(&mut events), Vec::<u32>::new());
}

#[test]
fn next_event_waits_for_one_published_later() {
    let bus = BroadcastEventBus::<u32>::default();
    let mut events = bus.subscribe();

    thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(30));
            bus.publish(7);
        });
        assert_eq!(next_event(&mut events, Duration::from_secs(10)), Some(7));
    });
    assert_eq!(next_event(&mut events, Duration::from_millis(20)), None);
}

#[test]
fn wait_for_event_skips_the_events_it_does_not_want() {
    let bus = BroadcastEventBus::<u32>::default();
    let mut events = bus.subscribe();
    for value in [1, 2, 3, 4] {
        bus.publish(value);
    }

    let found = wait_for_event(&mut events, Duration::from_secs(10), |value| {
        (value % 3 == 0).then_some(value * 10)
    });

    assert_eq!(found, Some(30));
    assert_eq!(drain(&mut events), [4]);
}

#[test]
fn a_fixed_clock_starts_at_the_given_millis() {
    let clock = fixed_clock(1_000);
    clock.advance(Duration::from_millis(5));

    assert_eq!(clock.now(), Timestamp::from_millis(1_005));
}

#[test]
fn a_migrated_database_is_ready_and_reopens_from_the_same_folder() {
    let dir = scratch_dir();

    let database = open_migrated_database(dir.path());
    assert!(database.status().is_ready(), "{:?}", database.status());
    assert_eq!(database.path(), Some(database_file(dir.path()).as_path()));
    close_database(database);

    let reopened = open_migrated_database(dir.path());
    assert!(
        matches!(
            reopened.status(),
            StorageStatus::Ready {
                migrated_from: None,
                ..
            }
        ),
        "{:?}",
        reopened.status()
    );
}

#[test]
fn a_database_reopened_as_newer_than_the_app_is_read_only() {
    let dir = scratch_dir();
    close_database(open_migrated_database(dir.path()));

    let database = reopen_newer_than_app(dir.path());

    assert!(matches!(
        database.status(),
        StorageStatus::NewerThanApp { .. }
    ));
    assert!(!database.is_writable());
}
