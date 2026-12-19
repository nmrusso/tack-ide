//! `ProcessGroupChild` against real process groups (a job object on Windows).

#![expect(
    clippy::expect_used,
    reason = "test helpers outside `#[test]` fns fail loudly on broken setup"
)]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;

use process::ProcessGroupChild;
use test_support::{TIMEOUT, eventually, process_exists, process_is_gone};

/// What the leader does once it started its grandchild.
#[derive(Clone, Copy)]
enum Then {
    /// Waits for the grandchild.
    Wait,
    /// Exits at once (status 0), leaving the grandchild running.
    Exit,
}

/// A shell that starts a long `sleep` (its grandchild, in its group), prints the sleep's pid,
/// then does `then`.
#[cfg(unix)]
fn grandchild_command(then: Then) -> Command {
    let then = match then {
        Then::Wait => "wait",
        Then::Exit => "exit 0",
    };
    let mut command = Command::new("/bin/sh");
    command.args(["-c", &format!("/bin/sleep 30 & echo $!; {then}")]);
    command
}

/// PowerShell starting a long `ping` through `cmd` (its grandchild), printing cmd's pid, then
/// doing `then`.
#[cfg(windows)]
fn grandchild_command(then: Then) -> Command {
    let then = match then {
        Then::Wait => "$p.WaitForExit()",
        Then::Exit => "exit 0",
    };
    let mut command = Command::new("powershell.exe");
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        &format!(
            "$p = Start-Process -FilePath $env:ComSpec -ArgumentList '/d','/c','ping -n 30 127.0.0.1 >NUL' -NoNewWindow -PassThru; [Console]::Out.WriteLine($p.Id); [Console]::Out.Flush(); {then}"
        ),
    ]);
    command
}

/// The leader of a group with a grandchild, and the grandchild's pid.
fn spawn_with_grandchild(then: Then) -> (ProcessGroupChild, u32) {
    let mut command = grandchild_command(then);
    command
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
    ignore = "Unix only: process groups (a job object holds the group on Windows, as the tests below show)"
)]
fn it_leads_its_own_process_group() {
    let (child, _) = spawn_with_grandchild(Then::Wait);

    let leader = child.id();

    assert_eq!(test_support::unix::process_group(leader), Some(leader));
}

#[test]
fn ending_it_kills_the_whole_group_and_reaps_the_leader() {
    let (mut child, grandchild) = spawn_with_grandchild(Then::Wait);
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
fn the_leader_exit_is_seen_without_reaping_it_so_the_group_can_still_be_ended() {
    let (mut child, grandchild) = spawn_with_grandchild(Then::Exit);

    assert!(child.wait_for_leader_exit());
    assert!(child.leader_exited());
    // Not reaped: still a zombie, so its pid (the group id) cannot be reused yet. Windows has no
    // zombies (the child's handle keeps its pid).
    if cfg!(unix) {
        assert!(process_exists(child.id()));
    }

    let status = child.end().expect("reaped");

    assert!(status.success());
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the helper {grandchild} left behind is still running"
    );
}

#[test]
fn reaping_a_leader_that_exited_does_not_signal_its_group() {
    let (mut child, grandchild) = spawn_with_grandchild(Then::Exit);
    assert!(child.wait_for_leader_exit());

    let status = child.reap().expect("reaped");
    child.kill_group();

    assert!(status.success());
    assert!(!process_is_gone(grandchild), "reap must not kill the group");
    test_support::kill_process(grandchild);
}

#[test]
fn dropping_it_unreaped_kills_the_group_and_reaps_the_leader() {
    let (child, grandchild) = spawn_with_grandchild(Then::Wait);
    let leader = child.id();

    drop(child);

    assert!(process_is_gone(leader));
    assert!(
        eventually(TIMEOUT, || process_is_gone(grandchild)),
        "the grandchild {grandchild} is still running"
    );
}

#[test]
fn its_group_can_be_killed_while_another_thread_waits_for_the_leader() {
    let (mut child, grandchild) = spawn_with_grandchild(Then::Wait);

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

/// What a program the app starts sees as its console window (Windows' `GetConsoleWindow`,
/// through PowerShell): `0` when it has none.
fn console_window_of_a_command() -> String {
    let probe = "Add-Type -Namespace Probe -Name Console -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern System.IntPtr GetConsoleWindow();'; [Probe.Console]::GetConsoleWindow()";
    let output = process::BoundedCommand::new("powershell.exe", std::time::Duration::from_secs(60))
        .args(["-NoProfile", "-NonInteractive", "-Command", probe])
        .run()
        .expect("powershell ran");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

#[test]
#[cfg_attr(not(windows), ignore = "Windows only: console windows")]
fn a_command_runs_without_a_console_window() {
    assert_eq!(console_window_of_a_command(), "0");
}
