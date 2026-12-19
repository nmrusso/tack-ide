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

/// `MAIN.as_str()` on `main`, the repository's default branch, and `LOGIN.as_str()` on `login`, both tracked.
fn module() -> Module {
    let module = Module::new();
    module.git.default_branch_is("main");
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[MAIN.as_str(), LOGIN.as_str()]);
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

    module.git.checkout(LOGIN.as_str(), Some("main"));
    module.watcher.fire(LOGIN.as_str(), &[RefreshReason::Head]);
    module.advance(600);
    sync_and_refresh(&module);

    assert_eq!(module.host.calls(), ["login"]);
}

#[test]
fn asking_about_the_default_branch_answers_none_without_asking_the_host() {
    let module = module();

    let asked = module
        .handlers
        .pull_request_for
        .handle(PullRequestForQuery {
            worktree_path: MAIN.to_string(),
        });
    let refreshed = module
        .handlers
        .refresh_pull_request
        .handle(RefreshPullRequestCommand {
            worktree_path: MAIN.to_string(),
        });

    assert_eq!(asked, Ok(None));
    assert_eq!(refreshed, Ok(None));
    assert!(module.host.calls().is_empty());
}
