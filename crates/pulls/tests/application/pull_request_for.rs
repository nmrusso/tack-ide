use std::path::Path;
use std::sync::Arc;
use std::thread;

use changes::RefreshReason;
use changes::wiring::FakeGit;
use pulls::{
    CheckState, CheckStateView, ChecksStateView, HostAnswer, HostAvailability,
    HostAvailabilityView, PullRequestForQuery, PullsError, RefreshDuePullRequestsCommand,
    RefreshPullRequestCommand, ReviewDecisionView, SyncTrackedWorktreesCommand,
};
use shared::KnownRoots;
use test_support::drain;

use crate::fakes::{LOGIN, MAIN, Module, check, pull_request};

fn query(folder: &str) -> PullRequestForQuery {
    PullRequestForQuery {
        worktree_path: folder.to_owned(),
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn answers_the_pull_request_of_the_branch_the_worktree_is_on() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .git
        .locate_at(&format!("{LOGIN}/src"), LOGIN, FakeGit::REPO);
    module.host.answer(
        "login",
        pull_request(
            42,
            "login",
            vec![
                check("lint", CheckState::Passing),
                check("test", CheckState::Failing),
            ],
        ),
    );

    let view = module
        .handlers
        .pull_request_for
        .handle(query(&format!("{LOGIN}/src")))
        .expect("answered")
        .expect("known");

    assert_eq!(view.repo, FakeGit::REPO);
    assert_eq!(view.branch, "login");
    assert_eq!(view.availability, HostAvailabilityView::Ok);
    let status = view.status.expect("a pull request");
    assert_eq!(status.number, 42);
    assert_eq!(
        status.review_decision,
        Some(ReviewDecisionView::ReviewRequired)
    );
    assert_eq!(status.unresolved_threads, Some(2));
    assert_eq!(status.checks_summary.state, ChecksStateView::Failing);
    assert_eq!(status.checks_summary.total, 2);
    assert_eq!(status.checks[0].name, "test");
    assert_eq!(status.checks[0].state, CheckStateView::Failing);
    assert_eq!(module.host.asked_from(), [Path::new(LOGIN)]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_branch_without_pull_request_is_known_with_no_status() {
    let module = Module::new();
    module.git.worktree(MAIN, Some("main"), None);

    let view = module
        .handlers
        .pull_request_for
        .handle(query(MAIN))
        .expect("answered")
        .expect("known");

    assert_eq!(view.status, None);
    assert_eq!(view.availability, HostAvailabilityView::Ok);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_folder_outside_git_or_a_detached_head_has_none_and_the_host_is_not_asked() {
    let module = Module::new();
    module.git.worktree(LOGIN, None, None);

    let detached = module.handlers.pull_request_for.handle(query(LOGIN));
    let outside = module.handlers.pull_request_for.handle(query("/tmp/notes"));

    assert_eq!(detached, Ok(None));
    assert_eq!(outside, Ok(None));
    assert!(module.host.calls().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn what_was_asked_less_than_a_minute_ago_is_answered_from_memory() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));

    module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("first");
    module.advance(59);
    module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("memory");
    assert_eq!(module.host.calls(), ["login"]);

    module.advance(1);
    module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("again");
    assert_eq!(module.host.calls(), ["login", "login"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_unavailable_host_is_an_availability_not_a_failure() {
    for availability in [
        HostAvailability::GhMissing,
        HostAvailability::NotAuthenticated,
        HostAvailability::UnsupportedRemote,
    ] {
        let module = Module::new();
        module.git.worktree(LOGIN, Some("login"), None);
        module
            .host
            .answer("login", HostAnswer::Unavailable(availability));

        let view = module
            .handlers
            .pull_request_for
            .handle(query(LOGIN))
            .expect("not a failure")
            .expect("known");

        assert_eq!(view.status, None);
        assert_eq!(view.availability, HostAvailabilityView::from(availability));
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_host_that_failed_before_ever_answering_leaves_it_unknown() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .host
        .answer("login", HostAnswer::Failed("network down".to_owned()));

    assert_eq!(
        module.handlers.pull_request_for.handle(query(LOGIN)),
        Ok(None)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn news_is_announced_once() {
    let module = Module::new();
    let mut events = module.subscribe();
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));

    module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("first");
    module.advance(60);
    module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("same");

    let announced = drain(&mut events);
    assert_eq!(announced.len(), 1);
    let known = &announced[0].pull_request;
    assert_eq!(known.key.branch(), "login");
    assert_eq!(known.status.as_ref().map(|status| status.number), Some(42));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn askers_of_the_same_branch_at_the_same_time_share_one_call() {
    let module = Arc::new(Module::new());
    module.git.worktree(MAIN, Some("login"), None);
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));
    module.host.hold();

    #[expect(
        clippy::needless_collect,
        reason = "every asker must be running before the host answers"
    )]
    let askers: Vec<_> = [MAIN, LOGIN, LOGIN]
        .into_iter()
        .map(|folder| {
            let module = module.clone();
            thread::spawn(move || module.handlers.pull_request_for.handle(query(folder)))
        })
        .collect();
    module.host.wait_for_in_flight(1);
    // The others are waiting for that answer, not asking.
    thread::sleep(std::time::Duration::from_millis(50));
    module.host.open();
    let answers: Vec<_> = askers
        .into_iter()
        .map(|asker| asker.join().expect("asker"))
        .collect();

    assert_eq!(module.host.calls(), ["login"]);
    for answer in answers {
        let view = answer.expect("answered").expect("known");
        assert_eq!(view.status.map(|status| status.number), Some(42));
    }
}

#[test]
fn a_relative_folder_is_refused() {
    let module = Module::new();
    assert_eq!(
        module.handlers.pull_request_for.handle(query("work/app")),
        Err(PullsError::RelativePath("work/app".to_owned()))
    );
}

struct Only(&'static str);

impl KnownRoots for Only {
    fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.0)
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn once_restricted_only_known_folders_are_served() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module.handlers.restrict_roots_to(Arc::new(Only(MAIN)));

    assert!(
        module
            .handlers
            .pull_request_for
            .handle(query(LOGIN))
            .is_ok()
    );
    assert_eq!(
        module.handlers.pull_request_for.handle(query("/etc")),
        Err(PullsError::UnknownRoot("/etc".to_owned()))
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_tracked_worktree_that_was_removed_keeps_the_pull_request_of_its_branch() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[LOGIN]);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));
    let track = |module: &Module| {
        module
            .handlers
            .sync_tracked_worktrees
            .handle(SyncTrackedWorktreesCommand {});
        module
            .handlers
            .refresh_due_pull_requests
            .handle(RefreshDuePullRequestsCommand {});
    };
    track(&module);

    // Removing a worktree takes its `HEAD` away.
    module.git.remove_worktree(LOGIN);
    module.watcher.fire(LOGIN, &[RefreshReason::Head]);
    module.locations.set_ended(&[], &[LOGIN]);
    module.advance(300);
    track(&module);
    module.advance(300);
    track(&module);

    assert_eq!(module.host.calls(), ["login", "login", "login"]);
    let view = module
        .handlers
        .pull_request_for
        .handle(query(LOGIN))
        .expect("answered")
        .expect("known");
    assert_eq!(view.worktrees, [LOGIN]);
    assert_eq!(view.status.map(|status| status.number), Some(42));
    let refreshed = module
        .handlers
        .refresh_pull_request
        .handle(RefreshPullRequestCommand {
            worktree_path: LOGIN.to_owned(),
        });
    assert!(refreshed.expect("answered").is_some());
    assert_eq!(module.host.calls().len(), 4);
}
