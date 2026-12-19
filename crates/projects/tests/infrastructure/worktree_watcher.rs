//! The worktree watcher (`notify`) on a temporary folder laid out as a common git dir: each
//! burst of registry changes is reported once, debounced by the windows it is given.

use std::fs;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use test_support::unix::symlink;

use projects::wiring::{WORKTREE_WATCH_DEBOUNCE, debounced_worktree_watcher};
use projects::{ProjectId, WorktreeChangeListener};
use shared::DebounceWindows;
use test_support::{TIMEOUT, eventually, inotify_watches_in, scratch_dir};

/// Quiet for long enough that a few writes in a row are never apart, loaded machine or not.
const BURST_WINDOWS: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(100), Duration::from_secs(5));

/// Long enough for a burst to be reported under normal load, for checks that nothing more is:
/// a late report on a loaded machine can only make them pass, never fail.
const SETTLE: Duration = Duration::from_millis(300);

#[derive(Default)]
struct RecordingListener {
    reported: Mutex<Vec<ProjectId>>,
}

impl RecordingListener {
    fn reported(&self) -> Vec<ProjectId> {
        self.reported.lock().expect("lock").clone()
    }

    /// Forgets what was reported once the watch settled: FSEvents (macOS) may report a change
    /// made right before the watch started.
    fn settle(&self) {
        eventually(SETTLE, || false);
        self.reported.lock().expect("lock").clear();
    }

    /// Waits until `count` reports came, then for any more within `SETTLE`.
    fn reports_after(&self, count: usize) -> Vec<ProjectId> {
        eventually(TIMEOUT, || self.reported().len() >= count);
        eventually(SETTLE, || false);
        self.reported()
    }
}

impl WorktreeChangeListener for RecordingListener {
    fn worktrees_may_have_changed(&self, project_id: ProjectId) {
        self.reported.lock().expect("lock").push(project_id);
    }
}

#[test]
fn the_production_windows_are_unchanged() {
    assert_eq!(
        WORKTREE_WATCH_DEBOUNCE,
        DebounceWindows::new(Duration::from_millis(150), Duration::from_millis(600))
    );
}

#[test]
fn each_burst_of_registry_changes_is_reported_once() {
    let scratch = scratch_dir();
    let repository = scratch.folder("app.git");
    fs::write(repository.join("HEAD"), "ref: refs/heads/main\n").expect("head");
    let project_id = ProjectId::new();
    let listener = Arc::new(RecordingListener::default());
    let watcher = debounced_worktree_watcher(BURST_WINDOWS);
    watcher
        .watch(project_id, &repository, listener.clone())
        .expect("watching");
    listener.settle();

    for branch in ["one", "two", "three"] {
        fs::write(
            repository.join("HEAD"),
            format!("ref: refs/heads/{branch}\n"),
        )
        .expect("head");
    }
    assert_eq!(
        listener.reports_after(1),
        [project_id],
        "one burst, one report"
    );

    fs::write(repository.join("HEAD"), "ref: refs/heads/main\n").expect("head");
    assert_eq!(
        listener.reports_after(2),
        [project_id, project_id],
        "a later burst is reported again"
    );
}

#[test]
fn nothing_is_reported_once_unwatched() {
    let scratch = scratch_dir();
    let repository = scratch.folder("app.git");
    let project_id = ProjectId::new();
    let listener = Arc::new(RecordingListener::default());
    let watcher = debounced_worktree_watcher(BURST_WINDOWS);
    watcher
        .watch(project_id, &repository, listener.clone())
        .expect("watching");

    watcher.unwatch(project_id);
    fs::write(repository.join("HEAD"), "ref: refs/heads/main\n").expect("head");

    assert!(listener.reports_after(0).is_empty());
    assert!(watcher.watched().is_empty());
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn links_in_the_registry_are_not_followed() {
    let scratch = scratch_dir();
    let outside = scratch.folder("outside");
    scratch.folder("outside/deep");
    let repository = scratch.folder("app.git");
    let registry = scratch.folder("app.git/worktrees");
    symlink(&outside, registry.join("escape")).expect("link");
    let watcher = debounced_worktree_watcher(BURST_WINDOWS);
    watcher
        .watch(
            ProjectId::new(),
            &repository,
            Arc::new(RecordingListener::default()),
        )
        .expect("watching");

    assert_eq!(inotify_watches_in(&registry), 1);
    assert_eq!(inotify_watches_in(&outside), 0);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn a_registry_that_is_a_link_is_not_followed_there_before_or_after() {
    let scratch = scratch_dir();
    let outside = scratch.folder("outside");
    let before = scratch.folder("before.git");
    symlink(&outside, before.join("worktrees")).expect("link");
    let after = scratch.folder("after.git");
    let listener = Arc::new(RecordingListener::default());
    let watcher = debounced_worktree_watcher(BURST_WINDOWS);
    for repository in [&before, &after] {
        watcher
            .watch(ProjectId::new(), repository, listener.clone())
            .expect("watching");
    }

    symlink(&outside, after.join("worktrees")).expect("link");
    assert_eq!(listener.reports_after(1).len(), 1, "the link is reported");

    assert_eq!(inotify_watches_in(&outside), 0);
}
