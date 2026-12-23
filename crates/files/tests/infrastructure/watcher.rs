use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use test_support::unix::symlink;

use files::wiring::{FILE_WATCH_DEBOUNCE, debounced_file_watcher};
use files::{FileRoot, FileWatcher, FilesChanged, UnwatchRootCommand, WatchRootCommand};
use shared::{BroadcastEventBus, DebounceWindows, EventBus, EventSubscription};
use test_support::inotify_watches_in;

use crate::support::{
    SETTLE, Scratch, WINDOWS, changed_paths, changes_until, no_environment, real,
};

/// How long a test waits for an expected change (it stops as soon as it arrives).
const WAIT: Duration = test_support::TIMEOUT;

fn watch(files: &files::wiring::FileHandlers, scratch: &Scratch) {
    let root = files
        .watch_root
        .handle(WatchRootCommand {
            root: scratch.root_str(),
        })
        .expect("watching");
    assert_eq!(root, scratch.root_str());
}

#[test]
fn the_production_windows_report_a_change_within_a_second() {
    assert_eq!(
        FILE_WATCH_DEBOUNCE,
        DebounceWindows::new(Duration::from_millis(150), Duration::from_millis(750))
    );
    assert!(FILE_WATCH_DEBOUNCE.max_delay < Duration::from_secs(1));
}

#[test]
fn reports_a_change_made_by_someone_else() {
    let scratch = Scratch::new();
    scratch.write("src/a.rs", "a");
    let mut real = real();
    watch(&real.handlers, &scratch);

    fs::write(scratch.root().join("src/a.rs"), "changed by the agent").expect("agent write");
    let target = scratch.root().join("src/a.rs");
    let paths = changed_paths(&mut real.changes, WAIT, |paths| paths.contains(&target));

    assert!(paths.contains(&target), "{paths:?}");
}

#[test]
fn a_burst_of_changes_is_one_event() {
    let scratch = Scratch::new();
    let names = ["a.txt", "b.txt", "c.txt", "d.txt"];
    for name in names {
        scratch.write(name, "before");
    }
    let bus = Arc::new(BroadcastEventBus::<FilesChanged>::default());
    let mut changes = bus.subscribe();
    // Quiet for long enough that a few writes in a row are never apart, loaded machine or not.
    let watcher = debounced_file_watcher(
        bus,
        DebounceWindows::new(Duration::from_millis(250), Duration::from_secs(5)),
        no_environment(),
    );
    watcher
        .watch(&FileRoot::new(scratch.root()).expect("absolute"))
        .expect("watching");

    for name in names {
        fs::write(scratch.root().join(name), "after").expect("write");
    }
    let written: Vec<PathBuf> = names.iter().map(|name| scratch.root().join(name)).collect();
    let events = changes_until(&mut changes, |paths| {
        written.iter().all(|path| paths.contains(path))
    });

    assert_eq!(events.len(), 1, "{events:?}");
    assert!(
        written.iter().all(|path| events[0].paths.contains(path)),
        "{events:?}"
    );
}

#[test]
fn new_folders_are_watched_and_ignored_or_git_folders_are_not() {
    let scratch = Scratch::new();
    scratch.write(".gitignore", "target/\n");
    scratch.write("target/debug/app", "bin");
    scratch.write(".git/HEAD", "ref");
    let mut real = real();
    watch(&real.handlers, &scratch);

    fs::write(scratch.root().join("target/debug/app"), "rebuilt").expect("build");
    fs::write(scratch.root().join(".git/HEAD"), "other").expect("git");
    fs::create_dir(scratch.root().join("docs")).expect("new folder");
    // The new folder is watched by the time its creation is published.
    let docs = scratch.root().join("docs");
    changed_paths(&mut real.changes, WAIT, |paths| paths.contains(&docs));
    fs::write(scratch.root().join("docs/new.md"), "# new").expect("new file");
    let new_file = scratch.root().join("docs/new.md");
    let paths = changed_paths(&mut real.changes, WAIT, |paths| paths.contains(&new_file));

    assert!(paths.contains(&new_file), "{paths:?}");
    let leaked: Vec<&PathBuf> = paths
        .iter()
        .filter(|p| {
            p.starts_with(scratch.root().join("target"))
                || p.starts_with(scratch.root().join(".git"))
        })
        .collect();
    assert!(leaked.is_empty(), "{leaked:?}");
}

#[test]
fn what_a_new_folder_of_the_tree_already_holds_is_reported() {
    let scratch = Scratch::new();
    let mut real = real();
    watch(&real.handlers, &scratch);

    // Written at once with its folders, before any of them can be watched.
    scratch.write("made/just/now/shot.png", "x");

    let shot = scratch.root().join("made/just/now/shot.png");
    let paths = changed_paths(&mut real.changes, WAIT, |paths| paths.contains(&shot));
    assert!(paths.contains(&shot), "{paths:?}");
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn the_tree_never_follows_a_link_there_before_or_after() {
    let scratch = Scratch::new();
    scratch.write("src/a.rs", "a");
    fs::create_dir(scratch.outside().join("deep")).expect("outside folder");
    symlink(scratch.outside(), scratch.root().join("before")).expect("link");
    let mut real = real();
    watch(&real.handlers, &scratch);

    symlink(scratch.outside(), scratch.root().join("src/after")).expect("link");
    let link = scratch.root().join("src/after");
    let paths = changed_paths(&mut real.changes, WAIT, |paths| paths.contains(&link));

    assert!(paths.contains(&link), "the link is listed: {paths:?}");
    assert_eq!(inotify_watches_in(&scratch.outside()), 0);
    assert_eq!(inotify_watches_in(&scratch.root()), 2, "root and src");
}

#[test]
fn unwatching_stops_the_reports() {
    let scratch = Scratch::new();
    let mut real = real();
    watch(&real.handlers, &scratch);
    real.handlers
        .unwatch_root
        .handle(UnwatchRootCommand {
            root: scratch.root_str(),
        })
        .expect("unwatched");

    fs::write(scratch.root().join("late.txt"), "late").expect("write");
    let paths = changed_paths(&mut real.changes, SETTLE, |_| false);

    assert!(paths.is_empty(), "{paths:?}");
}

/// A watcher of its own (as another module builds it) following only some entries of `scratch`.
fn watch_entries(
    scratch: &Scratch,
    entries: &[&str],
) -> (Arc<dyn FileWatcher>, EventSubscription<FilesChanged>) {
    let bus = Arc::new(BroadcastEventBus::<FilesChanged>::default());
    let changes = bus.subscribe();
    let watcher = debounced_file_watcher(bus, WINDOWS, no_environment());
    let root = FileRoot::new(scratch.root()).expect("absolute");
    let entries: Vec<String> = entries.iter().map(|entry| (*entry).to_owned()).collect();
    watcher.watch_entries(&root, &entries).expect("watching");
    (watcher, changes)
}

#[test]
fn watching_entries_follows_only_them_ignored_or_not() {
    let scratch = Scratch::new();
    scratch.write(".gitignore", "notes/\n");
    scratch.write("notes/a.md", "a");
    scratch.write("src/deep/b.rs", "b");
    let (_watcher, mut changes) = watch_entries(&scratch, &["notes"]);

    fs::write(scratch.root().join("src/deep/b.rs"), "changed").expect("write");
    fs::write(scratch.root().join("notes/a.md"), "changed").expect("write");
    let note = scratch.root().join("notes/a.md");
    let paths = changed_paths(&mut changes, WAIT, |paths| paths.contains(&note));

    assert!(
        paths.contains(&note),
        "an ignored entry is followed: {paths:?}"
    );
    let outside: Vec<&PathBuf> = paths
        .iter()
        .filter(|p| p.starts_with(scratch.root().join("src")))
        .collect();
    assert!(
        outside.is_empty(),
        "only the entries are followed: {outside:?}"
    );
}

#[test]
fn an_entry_created_after_the_watch_is_followed() {
    let scratch = Scratch::new();
    let (_watcher, mut changes) = watch_entries(&scratch, &[".CHANGELOG"]);

    fs::create_dir_all(scratch.root().join(".CHANGELOG/A-1")).expect("created");
    // The new entry is watched by the time its creation is published.
    let entry = scratch.root().join(".CHANGELOG");
    changed_paths(&mut changes, WAIT, |paths| paths.contains(&entry));
    fs::write(scratch.root().join(".CHANGELOG/A-1/PLAN.md"), "- [ ] T1").expect("plan");
    let plan = scratch.root().join(".CHANGELOG/A-1/PLAN.md");
    let paths = changed_paths(&mut changes, WAIT, |paths| paths.contains(&plan));

    assert!(paths.contains(&plan), "{paths:?}");
}
