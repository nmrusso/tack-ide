use std::collections::BTreeSet;
use std::path::PathBuf;

use changes::wiring::FakeGit;
use pulls::{RefreshDuePullRequestsCommand, SyncTrackedWorktreesCommand};

use crate::fakes::{LOGIN, MAIN, Module, path};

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
    module.git.worktree(MAIN, Some("main"), None);
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .git
        .locate_at(&format!("{LOGIN}/src"), LOGIN, FakeGit::REPO);
    module
        .locations
        .set(&[MAIN, LOGIN, &format!("{LOGIN}/src")]);

    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN, LOGIN]));
}

#[test]
fn a_worktree_nobody_works_in_any_more_is_dropped() {
    let module = Module::new();
    module.git.worktree(MAIN, Some("main"), None);
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[MAIN, LOGIN]);
    sync(&module);

    module.locations.set(&[MAIN]);
    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN]));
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
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[LOGIN]);

    sync(&module);
    assert!(module.host.calls().is_empty(), "syncing asks nothing");
    refresh_due(&module);

    assert_eq!(module.host.calls(), ["login"]);
}

#[test]
fn known_folders_cost_no_git_call_and_folders_outside_git_are_retried_after_a_minute() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[LOGIN, "/tmp/notes"]);

    sync(&module);
    sync(&module);
    assert_eq!(module.git.locate_calls(), 2);
    assert_eq!(watched(&module), set(&[LOGIN]));

    module.advance(60);
    sync(&module);
    assert_eq!(module.git.locate_calls(), 3);
}

#[test]
fn an_ended_subagents_worktree_stays_tracked_but_is_no_longer_watched() {
    let module = Module::new();
    module.git.worktree(MAIN, Some("main"), None);
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set(&[MAIN, LOGIN]);
    sync(&module);
    refresh_due(&module);

    module.locations.set_ended(&[MAIN], &[LOGIN]);
    sync(&module);

    assert_eq!(watched(&module), set(&[MAIN]));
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
    module.git.worktree(LOGIN, Some("login"), None);
    module
        .git
        .locate_at(&format!("{LOGIN}/src"), LOGIN, FakeGit::REPO);

    module
        .locations
        .set_ended(&[LOGIN], &[LOGIN, &format!("{LOGIN}/src")]);
    sync(&module);

    assert_eq!(watched(&module), set(&[LOGIN]));
}

#[test]
fn a_subagent_that_works_again_is_watched_and_its_branch_read_again() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set_ended(&[], &[LOGIN]);
    sync(&module);
    assert_eq!(watched(&module), set(&[]));
    refresh_due(&module);

    module.git.checkout(LOGIN, Some("signup"));
    module.locations.set(&[LOGIN]);
    sync(&module);
    refresh_due(&module);

    assert_eq!(watched(&module), set(&[LOGIN]));
    assert_eq!(module.host.calls(), ["login", "signup"]);
}

#[test]
fn a_cleared_subagents_branch_is_dropped() {
    let module = Module::new();
    module.git.worktree(LOGIN, Some("login"), None);
    module.locations.set_ended(&[], &[LOGIN]);
    sync(&module);
    refresh_due(&module);

    module.locations.set(&[]);
    sync(&module);
    module.advance(600);
    refresh_due(&module);

    assert_eq!(module.host.calls(), ["login"]);
}
