use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;

use changes::RefreshReason;
use pulls::{
    HostAnswer, PullRequestForQuery, RefreshDuePullRequestsCommand, SyncTrackedWorktreesCommand,
};
use test_support::{TIMEOUT, abs, drain, eventually};

use crate::fakes::{LOGIN, MAIN, Module, path, pull_request, thread_is_blocked};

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

/// `MAIN.as_str()` on `main` and `LOGIN.as_str()` on `login`, both tracked.
fn tracking_two_branches() -> Module {
    let module = Module::new();
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[MAIN.as_str(), LOGIN.as_str()]);
    sync(&module);
    module
}

fn sorted(mut calls: Vec<String>) -> Vec<String> {
    calls.sort();
    calls
}

#[test]
fn worktrees_on_the_same_branch_are_asked_about_once_and_all_named() {
    let module = Module::new();
    let mut events = module.subscribe();
    module.git.worktree(MAIN.as_str(), Some("login"), None);
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.locations.set(&[MAIN.as_str(), LOGIN.as_str()]);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));
    sync(&module);

    refresh_due(&module);

    assert_eq!(module.host.calls(), ["login"]);
    let announced = drain(&mut events);
    assert_eq!(announced.len(), 1);
    assert_eq!(
        announced[0].pull_request.worktrees,
        [path(MAIN.as_str()), path(LOGIN.as_str())]
    );
}

#[test]
fn tracked_branches_are_asked_about_again_every_minute() {
    let module = tracking_two_branches();
    refresh_due(&module);
    assert_eq!(sorted(module.host.calls()), ["login", "main"]);

    module.advance(59);
    refresh_due(&module);
    assert_eq!(module.host.calls().len(), 2);

    module.advance(1);
    refresh_due(&module);
    assert_eq!(module.host.calls().len(), 4);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads thread states in /proc, Linux only"
)]
#[test]
fn at_most_four_calls_are_in_flight() {
    let module = Arc::new(Module::new());
    let roots: Vec<String> = (0..10)
        .map(|index| abs(&format!("/work/app-{index}")))
        .collect();
    for (index, root) in roots.iter().enumerate() {
        module
            .git
            .worktree(root, Some(&format!("branch-{index}")), None);
    }
    let folders: Vec<&str> = roots.iter().map(String::as_str).collect();
    module.locations.set(&folders);
    sync(&module);
    module.host.hold();

    let refreshing = {
        let module = module.clone();
        thread::Builder::new()
            .name("pulls-refresh".to_owned())
            .spawn(move || refresh_due(&module))
            .expect("refresh started")
    };
    module.host.wait_for_in_flight(4);
    // Waiting for its workers: every one of them is started.
    assert!(
        eventually(TIMEOUT, || thread_is_blocked("pulls-refresh")),
        "the refresh never waited for its calls"
    );
    assert_eq!(module.host.in_flight(), 4);
    module.host.open();
    refreshing.join().expect("refresh");

    assert_eq!(module.host.calls().len(), 10);
    assert_eq!(module.host.most_in_flight.load(Ordering::SeqCst), 4);
}

#[cfg_attr(
    not(target_os = "linux"),
    ignore = "reads thread states in /proc, Linux only"
)]
#[test]
fn the_cap_holds_across_entry_points() {
    let module = Arc::new(Module::new());
    let roots: Vec<String> = (0..6)
        .map(|index| abs(&format!("/work/app-{index}")))
        .collect();
    for (index, root) in roots.iter().enumerate() {
        module
            .git
            .worktree(root, Some(&format!("branch-{index}")), None);
    }
    module.locations.set(&[
        roots[0].as_str(),
        roots[1].as_str(),
        roots[2].as_str(),
        roots[3].as_str(),
    ]);
    sync(&module);
    module.host.hold();
    let refreshing = {
        let module = module.clone();
        thread::spawn(move || refresh_due(&module))
    };
    module.host.wait_for_in_flight(4);

    let asking = {
        let module = module.clone();
        let folder = roots[5].clone();
        thread::Builder::new()
            .name("pulls-asker".to_owned())
            .spawn(move || {
                module
                    .handlers
                    .pull_request_for
                    .handle(PullRequestForQuery {
                        worktree_path: folder,
                    })
            })
            .expect("ask started")
    };
    // Blocked: at the gate with the others (a fifth in flight), or waiting for a place.
    assert!(
        eventually(TIMEOUT, || thread_is_blocked("pulls-asker")),
        "the fifth call never waited"
    );
    assert_eq!(
        module.host.in_flight(),
        4,
        "the fifth call waits for a place"
    );
    module.host.open();
    refreshing.join().expect("refresh");
    asking.join().expect("ask").expect("answered");

    assert_eq!(module.host.calls().len(), 5);
    assert_eq!(module.host.most_in_flight.load(Ordering::SeqCst), 4);
}

#[test]
fn a_change_of_the_refs_asks_again_within_seconds() {
    let module = tracking_two_branches();
    refresh_due(&module);
    module.advance(20);

    module.watcher.fire(LOGIN.as_str(), &[RefreshReason::Refs]);
    refresh_due(&module);
    assert_eq!(module.host.calls().len(), 2, "not before the push lands");

    module.advance(2);
    refresh_due(&module);
    assert_eq!(
        module.host.calls().len(),
        4,
        "both branches of the repository"
    );
}

#[test]
fn an_index_change_alone_asks_nothing() {
    let module = tracking_two_branches();
    refresh_due(&module);
    module.advance(20);

    module.watcher.fire(LOGIN.as_str(), &[RefreshReason::Index]);
    module.advance(5);
    refresh_due(&module);

    assert_eq!(module.host.calls().len(), 2);
}

#[test]
fn a_moved_head_has_its_branch_read_again_and_asked_about() {
    let module = tracking_two_branches();
    refresh_due(&module);
    module.advance(20);

    module.git.checkout(LOGIN.as_str(), Some("signup"));
    module.watcher.fire(LOGIN.as_str(), &[RefreshReason::Head]);
    refresh_due(&module);

    assert_eq!(
        module.host.calls().last().map(String::as_str),
        Some("signup")
    );
    assert_eq!(
        module.host.asked_from().last(),
        Some(&PathBuf::from(LOGIN.as_str()))
    );
}

#[test]
fn a_rate_limit_leaves_the_host_alone_then_resumes() {
    let module = Module::new();
    module.git.worktree(LOGIN.as_str(), Some("login"), None);
    module.git.worktree(MAIN.as_str(), Some("main"), None);
    module.locations.set(&[LOGIN.as_str()]);
    sync(&module);
    module.host.answer("login", HostAnswer::RateLimited);

    refresh_due(&module);
    assert_eq!(module.host.calls(), ["login"]);

    module.advance(30);
    module.watcher.fire(LOGIN.as_str(), &[RefreshReason::Refs]);
    module.advance(15);
    refresh_due(&module);
    let asked = module
        .handlers
        .pull_request_for
        .handle(PullRequestForQuery {
            worktree_path: MAIN.to_string(),
        });
    assert_eq!(asked, Ok(None), "nothing known, nothing asked");
    assert_eq!(module.host.calls(), ["login"]);

    module.advance(15);
    module
        .host
        .answer("login", pull_request(42, "login", Vec::new()));
    refresh_due(&module);
    assert_eq!(module.host.calls(), ["login", "login"]);
}
