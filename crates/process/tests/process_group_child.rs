//! `ProcessGroupChild` against real process groups.

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;

use process::ProcessGroupChild;
use test_support::{TIMEOUT, eventually, process_exists, process_is_gone};

/// A shell that starts a long `sleep` (its grandchild, in its group), prints the sleep's pid,
/// then runs `then`.
fn spawn_with_grandchild(then: &str) -> (ProcessGroupChild, u32) {
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", &format!("/bin/sleep 30 & echo $!; {then}")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = ProcessGroupChild::spawn(&mut command).expect("spawned");
    let stdout = child.take_stdout().expect("stdout");
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).expect("pid");
    (child, line.trim().parse().expect("pid"))
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn it_leads_its_own_process_group() {
    let (child, _) = spawn_with_grandchild("wait");

    let leader = child.id();

    assert_eq!(test_support::unix::process_group(leader), Some(leader));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn ending_it_kills_the_whole_group_and_reaps_the_leader() {
    let (mut child, grandchild) = spawn_with_grandchild("wait");
    let leader = child.id();
    assert!(!child.leader_exited());

    let status = child.end().expect("reaped");

    assert!(!status.success());
    assert!(process_is_gone(leader));
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn the_leader_exit_is_seen_without_reaping_it_so_the_group_can_still_be_ended() {
    let (mut child, grandchild) = spawn_with_grandchild("exit 0");

    assert!(child.wait_for_leader_exit());
    assert!(child.leader_exited());
    // Not reaped: still a zombie, so its pid (the group id) cannot be reused yet.
    assert!(process_exists(child.id()));

    let status = child.end().expect("reaped");

    assert!(status.success());
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the helper {grandchild} left behind is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn reaping_a_leader_that_exited_does_not_signal_its_group() {
    let (mut child, grandchild) = spawn_with_grandchild("exit 0");
    assert!(child.wait_for_leader_exit());

    let status = child.reap().expect("reaped");
    child.kill_group();

    assert!(status.success());
    assert!(!process_is_gone(grandchild), "reap must not kill the group");
    test_support::kill_process(grandchild);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn dropping_it_unreaped_kills_the_group_and_reaps_the_leader() {
    let (child, grandchild) = spawn_with_grandchild("wait");
    let leader = child.id();

    drop(child);

    assert!(process_is_gone(leader));
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T2: process groups and signals (job objects on Windows)"
)]
fn its_group_can_be_killed_while_another_thread_waits_for_the_leader() {
    let (mut child, grandchild) = spawn_with_grandchild("wait");

    // A waiter blocked on the leader shares it with whoever ends the group.
    let leader_exited = thread::scope(|scope| {
        let waiter = scope.spawn(|| child.wait_for_leader_exit());
        child.kill_group();
        waiter.join().expect("waiter")
    });

    assert!(leader_exited);
    assert!(!child.reap().expect("reaped").success());
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}
