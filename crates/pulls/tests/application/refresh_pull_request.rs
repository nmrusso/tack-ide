use pulls::{
    RefreshDuePullRequestsCommand, RefreshPullRequestCommand, SyncTrackedWorktreesCommand,
};
use test_support::drain;

use crate::fakes::{LOGIN, Module, pull_request};

fn refresh(folder: &str) -> RefreshPullRequestCommand {
    RefreshPullRequestCommand {
        worktree_path: folder.to_owned(),
    }
}

#[test]
fn on_demand_asks_now_even_when_it_was_just_asked() {
    let module = Module::new();
    let mut events = module.subscribe();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[LOGIN.as_str()]);
    module
        .handlers
        .sync_tracked_worktrees
        .handle(SyncTrackedWorktreesCommand {});
    module
        .handlers
        .refresh_due_pull_requests
        .handle(RefreshDuePullRequestsCommand {});
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));

    let view = module
        .handlers
        .refresh_pull_request
        .handle(refresh(LOGIN.as_str()))
        .expect("answered")
        .expect("known");

    assert_eq!(module.host.calls(), ["login", "login"]);
    assert_eq!(view.status.map(|status| status.number), Some(42));
    assert_eq!(view.worktrees, [LOGIN.as_str()]);
    let announced = drain(&mut events);
    assert_eq!(announced.len(), 2, "no pull request, then #42");
}

#[test]
fn a_detached_worktree_has_nothing_to_refresh() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), None, None);
    assert_eq!(
        module
            .handlers
            .refresh_pull_request
            .handle(refresh(LOGIN.as_str())),
        Ok(None)
    );
    assert!(module.host.calls().is_empty());
}
