use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use changes::wiring::{ChangesHandlers, ChangesPorts, cli_git_at, git_state_watcher};
use changes::{
    ChangesError, ChangesUpdated, ListChangesQuery, ListWorktreeChangesQuery,
    ReadWorktreeFileStatusQuery,
};
use shared::{BroadcastEventBus, TrustedRoots};
use test_support::{FakeTrustedRoots, trusting_everything};

use crate::support::{Repo, fixture};

fn handlers_with(program: PathBuf, timeout: Duration) -> ChangesHandlers {
    handlers_with_trust(program, timeout, trusting_everything())
}

fn handlers_with_trust(
    program: PathBuf,
    timeout: Duration,
    trusted: Arc<dyn TrustedRoots>,
) -> ChangesHandlers {
    ChangesHandlers::build(ChangesPorts {
        git: cli_git_at(program, timeout, trusted),
        watcher: git_state_watcher(),
        updated: Arc::new(BroadcastEventBus::<ChangesUpdated>::default()),
    })
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn git_runs_without_optional_locks() {
    let repo = Repo::with_initial_commit();
    repo.write("wip.txt", "w\n");
    let log = repo.scratch.path().join("git-calls.log");
    let handlers = handlers_with(fixture("recording_git.sh"), Duration::from_secs(10));

    handlers
        .list_worktree_changes
        .handle(ListWorktreeChangesQuery {
            directory: repo.dir(),
        })
        .expect("overview");

    let recorded = fs::read_to_string(&log).expect("git was called");
    assert!(!recorded.is_empty());
    assert!(
        recorded.lines().all(|line| line == "GIT_OPTIONAL_LOCKS=0"),
        "{recorded}"
    );
}

/// A status is read often: trusted, it costs `rev-parse` and `status`; untrusted, one more call
/// for the config.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn trust_adds_no_git_call_and_distrust_one() {
    let untrusted: Arc<dyn TrustedRoots> = Arc::new(FakeTrustedRoots::default());
    let trusting: Arc<dyn TrustedRoots> = trusting_everything();
    for (trusted, calls) in [(trusting, 2), (untrusted, 3)] {
        let repo = Repo::with_initial_commit();
        let handlers = handlers_with_trust(
            fixture("recording_git.sh"),
            Duration::from_secs(10),
            trusted,
        );

        handlers
            .read_worktree_file_status
            .handle(ReadWorktreeFileStatusQuery { root: repo.dir() })
            .expect("status");

        let log = repo.scratch.path().join("git-calls.log");
        let recorded = fs::read_to_string(log).expect("git was called");
        assert_eq!(recorded.lines().count(), calls);
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_git_that_does_not_answer_is_killed_at_the_timeout() {
    let repo = Repo::with_initial_commit();
    let handlers = handlers_with(fixture("hangs.sh"), Duration::from_millis(300));
    let started = Instant::now();

    let error = handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: repo.dir(),
        })
        .expect_err("timed out");

    assert!(
        matches!(error, ChangesError::GitTimedOut { millis: 300, .. }),
        "{error:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_missing_git_is_unavailable() {
    let repo = Repo::with_initial_commit();
    let handlers = handlers_with(
        PathBuf::from("/nonexistent/bin/git"),
        Duration::from_secs(1),
    );

    let error = handlers
        .list_changes
        .handle(ListChangesQuery {
            directory: repo.dir(),
        })
        .expect_err("no git");

    assert!(
        matches!(error, ChangesError::GitUnavailable(_)),
        "{error:?}"
    );
}
