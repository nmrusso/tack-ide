//! A followed worktree announces its changes by itself (`ChangesUpdated`) when its git state
//! changes on disk — its index, its `HEAD`, the repository's refs — or when files of its
//! working tree change, debounced. Real git and the real watcher, on temporary repositories.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use test_support::unix::symlink;

use changes::wiring::{
    ChangesHandlers, ChangesPorts, GIT_STATE_DEBOUNCE, GIT_TIMEOUT, debounced_git_state_watcher,
    restricted_cli_git,
};
use changes::{
    ChangesUpdated, FollowChangesCommand, NoteWorkingTreeChangeCommand, RefreshReason,
    UnfollowAllChangesCommand,
};
use shared::{BroadcastEventBus, DebounceWindows, EventBus, EventSubscription};
use test_support::{TIMEOUT, drain, eventually, git, inotify_watches_in, wait_for_event};

use crate::support::Repo;

/// The watcher's debounce in these tests: short, so a burst is announced within milliseconds.
const WINDOWS: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(30), Duration::from_millis(200));

/// For the burst test: quiet for long enough that calls in a row are never apart, loaded
/// machine or not.
const BURST_WINDOWS: DebounceWindows =
    DebounceWindows::new(Duration::from_millis(100), Duration::from_secs(5));

/// Long enough for a burst to be announced under normal load, for checks that nothing (more)
/// is: a late announcement on a loaded machine can only make them pass, never fail.
const SETTLE: Duration = Duration::from_millis(300);

struct Following {
    repo: Repo,
    handlers: ChangesHandlers,
    updated: EventSubscription<ChangesUpdated>,
}

fn following() -> Following {
    following_with(WINDOWS)
}

fn following_with(windows: DebounceWindows) -> Following {
    let repo = Repo::with_initial_commit();
    let bus = Arc::new(BroadcastEventBus::<ChangesUpdated>::default());
    let updated = bus.subscribe();
    let handlers = ChangesHandlers::build(ChangesPorts {
        git: restricted_cli_git(GIT_TIMEOUT),
        watcher: debounced_git_state_watcher(windows),
        updated: bus,
    });
    Following {
        repo,
        handlers,
        updated,
    }
}

impl Following {
    fn follow(&self, root: &Path) {
        self.handlers
            .follow_changes
            .handle(FollowChangesCommand {
                root: root.to_path_buf(),
            })
            .expect("followed");
    }

    /// Every announcement within `within` (the whole window: nothing more must come).
    fn announced(&mut self, within: Duration) -> Vec<ChangesUpdated> {
        let mut seen = Vec::new();
        eventually(within, || {
            seen.extend(drain(&mut self.updated));
            false
        });
        seen
    }

    /// Waits for an announcement for `root`.
    fn announced_for(&mut self, root: &Path) -> Option<ChangesUpdated> {
        wait_for_event(&mut self.updated, TIMEOUT, |update| {
            (update.root == root).then_some(update)
        })
    }
}

#[test]
fn the_production_windows_are_unchanged() {
    assert_eq!(
        GIT_STATE_DEBOUNCE,
        DebounceWindows::new(Duration::from_millis(300), Duration::from_millis(1_000))
    );
}

#[test]
fn staging_committing_and_switching_branch_in_the_main_worktree_announce_its_changes() {
    let mut on = following();
    let root = on.repo.root.clone();
    on.follow(&root);

    on.repo.write("src/new.rs", "pub fn two() {}\n");
    on.repo.git(&["add", "-A"]);
    assert!(on.announced_for(&root).is_some(), "the index changed");

    on.repo.git(&["commit", "-q", "-m", "two"]);
    assert!(
        on.announced_for(&root).is_some(),
        "a commit moved the branch"
    );

    on.repo.git(&["checkout", "-q", "-b", "other"]);
    assert!(on.announced_for(&root).is_some(), "HEAD changed");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_linked_worktree_is_followed_through_its_own_git_dir_and_the_common_refs() {
    let mut on = following();
    let feature = on.repo.add_worktree("feature");
    on.follow(&feature);
    let repository = on.repo.root.join(".git");

    crate::support::write_in(&feature, "f.txt", "f\n");
    git(&feature, &["add", "-A"]);
    let staged = on.announced_for(&feature).expect("its own index changed");
    assert_eq!(
        staged.repository, repository,
        "announced with its repository"
    );

    git(&feature, &["commit", "-q", "-m", "f"]);
    let committed = on.announced_for(&feature).expect("its branch moved");
    assert_eq!(
        committed.repository, repository,
        "announced with its repository"
    );
}

#[test]
fn working_tree_changes_are_announced_once_per_burst() {
    let mut on = following_with(BURST_WINDOWS);
    let root = on.repo.root.clone();
    on.follow(&root);

    for name in ["a", "b", "c"] {
        on.handlers
            .note_working_tree_change
            .handle(NoteWorkingTreeChangeCommand {
                root: root.clone(),
                paths: vec![root.join(name)],
            });
    }

    let first = on.announced_for(&root).expect("the burst is announced");
    let more = on.announced(SETTLE);
    assert_eq!(
        first,
        ChangesUpdated {
            root: root.clone(),
            repository: root.join(".git"),
            reasons: vec![RefreshReason::WorkingTree],
        }
    );
    assert!(more.is_empty(), "announced once: {more:?}");
}

#[test]
fn nothing_is_announced_for_a_worktree_no_longer_followed() {
    let mut on = following();
    let root: PathBuf = on.repo.root.clone();
    on.follow(&root);

    assert_eq!(
        on.handlers
            .unfollow_all_changes
            .handle(UnfollowAllChangesCommand),
        1
    );
    on.repo.write("x.txt", "x\n");
    on.repo.git(&["add", "-A"]);

    assert!(on.announced(SETTLE).is_empty());
}

#[test]
fn reading_the_changes_announces_nothing_so_a_refresh_never_feeds_itself() {
    let mut on = following();
    let root = on.repo.root.clone();
    on.repo
        .write("src/lib.rs", "pub fn one() { /* edited */ }\n");
    on.follow(&root);

    for _ in 0..3 {
        on.handlers
            .list_changes
            .handle(changes::ListChangesQuery {
                directory: on.repo.dir(),
            })
            .expect("listed");
    }

    assert!(on.announced(SETTLE).is_empty());
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn links_in_the_refs_are_not_followed() {
    let mut on = following();
    let outside = on.repo.scratch.folder("outside");
    on.repo.scratch.folder("outside/deep");
    symlink(&outside, on.repo.root.join(".git/refs/escape")).expect("link");
    let root = on.repo.root.clone();
    on.follow(&root);

    assert_eq!(inotify_watches_in(&outside), 0);

    on.repo.git(&["branch", "next"]);
    on.announced_for(&root).expect("a new ref is announced");
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "counts inotify watches, Linux only"
)]
#[test]
fn refs_that_are_a_link_are_left_out_and_the_rest_is_followed() {
    let mut on = following();
    let outside = on.repo.scratch.path().join("outside");
    let refs = on.repo.root.join(".git/refs");
    fs::rename(&refs, &outside).expect("moved");
    symlink(&outside, &refs).expect("link");
    let root = on.repo.root.clone();
    on.follow(&root);

    assert_eq!(inotify_watches_in(&outside), 0);

    on.repo.write("src/new.rs", "pub fn two() {}\n");
    on.repo.git(&["add", "src/new.rs"]);
    on.announced_for(&root).expect("staging is announced");
}
