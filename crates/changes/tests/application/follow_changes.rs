//! The Changes panel refreshes by itself: the worktrees whose changes are shown are followed
//! (their git state watched, their working-tree file events noted), and a change announces
//! `ChangesUpdated`.

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use changes::{
    ChangesUpdated, FollowChangesCommand, GitLocation, NoteWorkingTreeChangeCommand, RefreshReason,
    UnfollowAllChangesCommand,
};
use test_support::{TIMEOUT, abs, abs_path, drain};

use crate::fakes::{Fixture, REPO, feature_root, fixture, main_root};

fn follow(fixture: &Fixture, root: &str) {
    fixture
        .handlers
        .follow_changes
        .handle(FollowChangesCommand {
            root: abs_path(root),
        })
        .expect("followed");
}

/// `root` and `paths` in their Unix spelling or already this system's (`abs` is idempotent).
fn note(fixture: &Fixture, root: &str, paths: &[&str]) {
    fixture
        .handlers
        .note_working_tree_change
        .handle(NoteWorkingTreeChangeCommand {
            root: abs_path(root),
            paths: paths.iter().map(|path| abs_path(path)).collect(),
        });
}

#[test]
fn a_worktree_shown_is_followed_once() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("h1"));

    follow(&fixture, main_root());
    follow(&fixture, main_root());

    assert_eq!(fixture.watcher.roots(), [PathBuf::from(main_root())]);
    assert_eq!(
        fixture.watcher.listener(main_root()).0,
        GitLocation {
            root: PathBuf::from(main_root()),
            repository: PathBuf::from(REPO),
        }
    );
}

#[test]
fn a_folder_outside_git_is_not_followed() {
    let fixture = fixture();

    let refused = fixture
        .handlers
        .follow_changes
        .handle(FollowChangesCommand {
            root: PathBuf::from("/tmp/plain"),
        });

    assert!(refused.is_err());
    assert!(fixture.watcher.roots().is_empty());
}

#[test]
fn past_eight_worktrees_the_one_shown_longest_ago_stops_being_followed() {
    let fixture = fixture();
    let roots: Vec<String> = (0..9).map(|n| abs(&format!("/work/wt-{n}"))).collect();
    for root in &roots {
        fixture.git.worktree(root, None, None);
    }
    for root in &roots[..8] {
        follow(&fixture, root);
    }
    // Shown again: the most recent now.
    follow(&fixture, &roots[0]);

    follow(&fixture, &roots[8]);

    assert_eq!(fixture.watcher.unwatched(), [PathBuf::from(&roots[1])]);
    assert_eq!(fixture.watcher.roots().len(), 8);
}

#[test]
fn a_change_of_git_state_announces_the_worktrees_changes() {
    let mut fixture = fixture();
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    follow(&fixture, feature_root());

    let (location, listener) = fixture.watcher.listener(feature_root());
    listener.git_state_changed(&location, &[RefreshReason::Index, RefreshReason::Refs]);

    assert_eq!(
        drain(&mut fixture.updated),
        [ChangesUpdated {
            root: PathBuf::from(feature_root()),
            repository: PathBuf::from(REPO),
            reasons: vec![RefreshReason::Index, RefreshReason::Refs],
        }]
    );
}

#[test]
fn working_tree_changes_go_to_the_deepest_followed_worktree_they_are_in() {
    let fixture = fixture();
    let nested = abs("/work/app/.claude/worktrees/x");
    let nested = nested.as_str();
    fixture.git.worktree(main_root(), Some("main"), Some("h1"));
    fixture.git.worktree(nested, Some("x"), Some("h1"));
    follow(&fixture, main_root());
    follow(&fixture, nested);

    note(
        &fixture,
        main_root(),
        &["/work/app/src/a.rs", "/work/app/src/b.rs"],
    );
    note(
        &fixture,
        main_root(),
        &["/work/app/.claude/worktrees/x/src/a.rs"],
    );
    note(&fixture, "/work/app/src", &[]);
    note(&fixture, "/elsewhere", &["/elsewhere/a.rs"]);

    assert_eq!(
        fixture.watcher.working_tree_changes(),
        [
            PathBuf::from(main_root()),
            PathBuf::from(nested),
            PathBuf::from(main_root()),
        ],
        "once per worktree and burst; nothing for a folder in no followed worktree"
    );
}

#[test]
fn unfollowing_everything_stops_every_watch() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("h1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    follow(&fixture, main_root());
    follow(&fixture, feature_root());

    let stopped = fixture
        .handlers
        .unfollow_all_changes
        .handle(UnfollowAllChangesCommand);

    assert_eq!(stopped, 2);
    assert!(fixture.watcher.roots().is_empty());
    note(&fixture, main_root(), &["/work/app/a.rs"]);
    assert!(fixture.watcher.working_tree_changes().is_empty());
}

#[test]
fn a_slow_git_lookup_of_one_worktree_does_not_hold_up_the_changes_of_another() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("h1"));
    fixture
        .git
        .worktree(feature_root(), Some("feature"), Some("h1"));
    follow(&fixture, feature_root());
    let hold = fixture.git.hold_locate(main_root());
    let following = {
        let follow_changes = fixture.handlers.follow_changes.clone();
        thread::spawn(move || {
            follow_changes.handle(FollowChangesCommand {
                root: PathBuf::from(main_root()),
            })
        })
    };
    hold.wait_entered();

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
    let processed = noted.recv_timeout(TIMEOUT);
    hold.release();

    assert!(
        processed.is_ok(),
        "the note waited for the other worktree's git lookup"
    );
    following.join().expect("follow thread").expect("followed");
    assert_eq!(
        fixture.watcher.working_tree_changes(),
        [PathBuf::from(feature_root())]
    );
    assert_eq!(
        fixture.watcher.roots(),
        [PathBuf::from(feature_root()), PathBuf::from(main_root())]
    );
}

#[test]
fn two_follows_of_one_worktree_racing_watch_it_once() {
    let fixture = fixture();
    fixture.git.worktree(main_root(), Some("main"), Some("h1"));
    let hold = fixture.git.hold_locate(main_root());
    let first = {
        let follow_changes = fixture.handlers.follow_changes.clone();
        thread::spawn(move || {
            follow_changes.handle(FollowChangesCommand {
                root: PathBuf::from(main_root()),
            })
        })
    };
    hold.wait_entered();

    // The second one locates (unheld) and starts the watch while the first is still locating.
    let (second_tx, second) = mpsc::channel();
    {
        let follow_changes = fixture.handlers.follow_changes.clone();
        thread::spawn(move || {
            let followed = follow_changes.handle(FollowChangesCommand {
                root: PathBuf::from(main_root()),
            });
            second_tx.send(followed).ok();
        });
    }
    let second = second.recv_timeout(TIMEOUT);
    hold.release();

    assert!(
        matches!(second, Ok(Ok(()))),
        "the second follow waited for the first one's git lookup: {second:?}"
    );
    first.join().expect("follow thread").expect("followed");
    assert_eq!(fixture.watcher.roots(), [PathBuf::from(main_root())]);
}
