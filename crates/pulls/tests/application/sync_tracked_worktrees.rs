use std::collections::BTreeSet;
use std::path::PathBuf;

use changes::wiring::FakeGit;
use pulls::{RefreshDuePullRequestsCommand, SyncTrackedWorktreesCommand};
use test_support::abs;

use crate::fakes::{LOGIN, LOGIN_SRC, MAIN, Module, path};

fn sync(module: &Module) {
    module
        .handlers
        .sync_tracked_worktrees
        .handle(SyncTrackedWorktreesCommand {});
}

fn refresh_due(module: &Module) {
    module
        .handlers
        .refresh_due_pull_requests
        .handle(RefreshDuePullRequestsCommand {});
}

fn set(roots: &[&str]) -> BTreeSet<PathBuf> {
    roots.iter().map(|root| path(root)).collect()
}

/// The worktrees watched now; each must be watched once.
fn watched(module: &Module) -> BTreeSet<PathBuf> {
    let roots = module.watcher.roots();
    let watched: BTreeSet<PathBuf> = roots.iter().cloned().collect();
    assert_eq!(
        watched.len(),
        roots.len(),
        "a worktree watched twice: {roots:?}"
    );
    watched
}

#[test]
fn the_worktrees_work_happens_in_are_watched_once_each() {
    let module = Module::new();
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module
        .git
        .locate_at(LOGIN_SRC.as_str(), LOGIN.as_str(), FakeGit::REPO);
    module
        .locations
        .set(&[MAIN.as_str(), LOGIN.as_str(), LOGIN_SRC.as_str()]);

    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN.as_str(), LOGIN.as_str()]));
}

#[test]
fn a_worktree_nobody_works_in_any_more_is_dropped() {
    let module = Module::new();
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[MAIN.as_str(), LOGIN.as_str()]);
    sync(&module);

    module.locations.set(&[MAIN.as_str()]);
    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN.as_str()]));
    module.advance(60);
    refresh_due(&module);
    assert_eq!(
        module.host.calls(),
        ["main"],
        "login is no longer asked about"
    );
}

#[test]
fn a_tracked_branch_is_asked_about_on_the_next_refresh() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[LOGIN.as_str()]);

    sync(&module);
    assert!(module.host.calls().is_empty(), "syncing asks nothing");
    refresh_due(&module);

    assert_eq!(module.host.calls(), ["login"]);
}

#[test]
fn known_folders_cost_no_git_call_and_folders_outside_git_are_retried_after_a_minute() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[LOGIN.as_str(), &abs("/tmp/notes")]);

    sync(&module);
    sync(&module);
    assert_eq!(module.git.locate_calls(), 2);
    assert_eq!(watched(&module), set(&[LOGIN.as_str()]));

    module.advance(60);
    sync(&module);
    assert_eq!(module.git.locate_calls(), 3);
}

#[test]
fn an_ended_subagents_worktree_stays_tracked_but_is_no_longer_watched() {
    let module = Module::new();
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[MAIN.as_str(), LOGIN.as_str()]);
    sync(&module);
    refresh_due(&module);

    module
        .locations
        .set_ended(&[MAIN.as_str()], &[LOGIN.as_str()]);
    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN.as_str()]));
    module.advance(300);
    refresh_due(&module);
    assert_eq!(
        module.host.calls().iter().filter(|b| *b == "login").count(),
        2,
        "its pull request is still followed"
    );
}

#[test]
fn a_worktree_someone_else_still_works_in_stays_active() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module
        .git
        .locate_at(LOGIN_SRC.as_str(), LOGIN.as_str(), FakeGit::REPO);

    module
        .locations
        .set_ended(&[LOGIN.as_str()], &[LOGIN.as_str(), LOGIN_SRC.as_str()]);
    sync(&module);

    assert_eq!(watched(&module), set(&[LOGIN.as_str()]));
}

#[test]
fn a_subagent_that_works_again_is_watched_and_its_branch_read_again() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set_ended(&[], &[LOGIN.as_str()]);
    sync(&module);
    assert_eq!(watched(&module), set(&[]));
    refresh_due(&module);

    module.git.checkout(LOGIN.as_str(), Some("signup"));
    module.locations.set(&[LOGIN.as_str()]);
    sync(&module);
    refresh_due(&module);

    assert_eq!(watched(&module), set(&[LOGIN.as_str()]));
    assert_eq!(module.host.calls(), ["login", "signup"]);
}

#[test]
fn a_cleared_subagents_branch_is_dropped() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set_ended(&[], &[LOGIN.as_str()]);
    sync(&module);
    refresh_due(&module);

    module.locations.set(&[]);
    sync(&module);
    module.advance(600);
    refresh_due(&module);

    assert_eq!(module.host.calls(), ["login"]);
}
