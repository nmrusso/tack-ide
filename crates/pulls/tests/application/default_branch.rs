use changes::RefreshReason;
use pulls::{
    PullRequestForQuery, RefreshDuePullRequestsCommand, RefreshPullRequestCommand,
    SyncTrackedWorktreesCommand,
};

use crate::fakes::{LOGIN, MAIN, Module};

fn sync_and_refresh(module: &Module) {
    module
        .handlers
        .sync_tracked_worktrees
        .handle(SyncTrackedWorktreesCommand {});
    module
        .handlers
        .refresh_due_pull_requests
        .handle(RefreshDuePullRequestsCommand {});
}

/// `MAIN` on `main`, the repository's default branch, and `LOGIN` on `login`, both tracked.
fn module() -> Module {
    let module = Module::new();
    module.git.default_branch_is("main");
    module.git.worktree(MAIN, Some("main"), None);
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[MAIN, LOGIN]);
    module
}

#[test]
fn the_default_branch_is_never_asked_about() {
    let module = module();

    sync_and_refresh(&module);
    module.advance(600);
    sync_and_refresh(&module);

    assert_eq!(module.host.calls(), ["login", "login"]);
}

#[test]
fn a_worktree_moving_to_the_default_branch_is_no_longer_asked_about() {
    let module = module();
    sync_and_refresh(&module);

    module.git.checkout(LOGIN, Some("main"));
    module.watcher.fire(LOGIN, &[RefreshReason::Head]);
    module.advance(600);
    sync_and_refresh(&module);

    assert_eq!(module.host.calls(), ["login"]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn asking_about_the_default_branch_answers_none_without_asking_the_host() {
    let module = module();

    let asked = module
        .handlers
        .pull_request_for
        .handle(PullRequestForQuery {
            worktree_path: MAIN.to_owned(),
        });
    let refreshed = module
        .handlers
        .refresh_pull_request
        .handle(RefreshPullRequestCommand {
            worktree_path: MAIN.to_owned(),
        });

    assert_eq!(asked, Ok(None));
    assert_eq!(refreshed, Ok(None));
    assert!(module.host.calls().is_empty());
}
