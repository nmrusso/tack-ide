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
use test_support::{TIMEOUT, drain};

use crate::fakes::{FEATURE, Fixture, MAIN, REPO, fixture};

fn follow(fixture: &Fixture, root: &str) {
    fixture
        .handlers
        .follow_changes
        .handle(FollowChangesCommand {
            root: PathBuf::from(root),
        })
        .expect("followed");
}

fn note(fixture: &Fixture, root: &str, paths: &[&str]) {
    fixture
        .handlers
        .note_working_tree_change
        .handle(NoteWorkingTreeChangeCommand {
            root: PathBuf::from(root),
            paths: paths.iter().map(PathBuf::from).collect(),
        });
}

#[test]
fn a_worktree_shown_is_followed_once() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h1"));

    follow(&fixture, MAIN);
    follow(&fixture, MAIN);

    assert_eq!(fixture.watcher.roots(), [PathBuf::from(MAIN)]);
    assert_eq!(
        fixture.watcher.listener(MAIN).0,
        GitLocation {
            root: PathBuf::from(MAIN),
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
    let roots: Vec<String> = (0..9).map(|n| format!("/work/wt-{n}")).collect();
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
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    follow(&fixture, FEATURE);

    let (location, listener) = fixture.watcher.listener(FEATURE);
    listener.git_state_changed(&location, &[RefreshReason::Index, RefreshReason::Refs]);

    assert_eq!(
        drain(&mut fixture.updated),
        [ChangesUpdated {
            root: PathBuf::from(FEATURE),
            repository: PathBuf::from(REPO),
            reasons: vec![RefreshReason::Index, RefreshReason::Refs],
        }]
    );
}

#[test]
fn working_tree_changes_go_to_the_deepest_followed_worktree_they_are_in() {
    let fixture = fixture();
    let nested = "/work/app/.claude/worktrees/x";
    fixture.git.worktree(MAIN, Some("main"), Some("h1"));
    fixture.git.worktree(nested, Some("x"), Some("h1"));
    follow(&fixture, MAIN);
    follow(&fixture, nested);

    note(
        &fixture,
        MAIN,
        &["/work/app/src/a.rs", "/work/app/src/b.rs"],
    );
    note(&fixture, MAIN, &["/work/app/.claude/worktrees/x/src/a.rs"]);
    note(&fixture, "/work/app/src", &[]);
    note(&fixture, "/elsewhere", &["/elsewhere/a.rs"]);

    assert_eq!(
        fixture.watcher.working_tree_changes(),
        [
            PathBuf::from(MAIN),
            PathBuf::from(nested),
            PathBuf::from(MAIN),
        ],
        "once per worktree and burst; nothing for a folder in no followed worktree"
    );
}

#[test]
fn unfollowing_everything_stops_every_watch() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    follow(&fixture, MAIN);
    follow(&fixture, FEATURE);

    let stopped = fixture
        .handlers
        .unfollow_all_changes
        .handle(UnfollowAllChangesCommand);

    assert_eq!(stopped, 2);
    assert!(fixture.watcher.roots().is_empty());
    note(&fixture, MAIN, &["/work/app/a.rs"]);
    assert!(fixture.watcher.working_tree_changes().is_empty());
}

#[test]
fn a_slow_git_lookup_of_one_worktree_does_not_hold_up_the_changes_of_another() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h1"));
    fixture.git.worktree(FEATURE, Some("feature"), Some("h1"));
    follow(&fixture, FEATURE);
    let hold = fixture.git.hold_locate(MAIN);
    let following = {
        let follow_changes = fixture.handlers.follow_changes.clone();
        thread::spawn(move || {
            follow_changes.handle(FollowChangesCommand {
                root: PathBuf::from(MAIN),
            })
        })
    };
    hold.wait_entered();

    let (noted_tx, noted) = mpsc::channel();
    {
        let note_working_tree_change = fixture.handlers.note_working_tree_change.clone();
        thread::spawn(move || {
            note_working_tree_change.handle(NoteWorkingTreeChangeCommand {
                root: PathBuf::from(FEATURE),
                paths: vec![PathBuf::from("/work/app-feature/a.rs")],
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
        [PathBuf::from(FEATURE)]
    );
    assert_eq!(
        fixture.watcher.roots(),
        [PathBuf::from(FEATURE), PathBuf::from(MAIN)]
    );
}

#[test]
fn two_follows_of_one_worktree_racing_watch_it_once() {
    let fixture = fixture();
    fixture.git.worktree(MAIN, Some("main"), Some("h1"));
    let hold = fixture.git.hold_locate(MAIN);
    let first = {
        let follow_changes = fixture.handlers.follow_changes.clone();
        thread::spawn(move || {
            follow_changes.handle(FollowChangesCommand {
                root: PathBuf::from(MAIN),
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
                root: PathBuf::from(MAIN),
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
    assert_eq!(fixture.watcher.roots(), [PathBuf::from(MAIN)]);
}
