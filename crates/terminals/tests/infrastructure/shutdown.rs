use terminals::KillAllTerminalsCommand;

use crate::support::{Shell, is_alive, process_group};

/// The app-exit path: a shell with a background job (in its own process group, since the
/// interactive shell has job control) leaves no process behind.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn killing_all_terminals_ends_the_shell_and_its_background_jobs() {
    let shell = Shell::spawn();
    let (shell_pid, job_pid) = shell.start_background_job();
    assert!(is_alive(shell_pid) && is_alive(job_pid));
    assert_ne!(
        process_group(job_pid),
        process_group(shell_pid),
        "job control should put the background job in its own process group"
    );

    let killed = shell
        .handlers
        .kill_all_terminals
        .handle(KillAllTerminalsCommand);

    // `kill_all` returns only once they are gone: the app may exit right after it.
    assert_eq!(killed, 1);
    assert!(!is_alive(shell_pid), "the shell outlived kill_all");
    assert!(!is_alive(job_pid), "the background job outlived kill_all");
}

/// Killing all terminals twice (signal path, then the exit event) finds nothing the second time.
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn killing_all_terminals_twice_kills_nothing_the_second_time() {
    let shell = Shell::spawn();

    assert_eq!(
        shell
            .handlers
            .kill_all_terminals
            .handle(KillAllTerminalsCommand),
        1
    );
    assert_eq!(
        shell
            .handlers
            .kill_all_terminals
            .handle(KillAllTerminalsCommand),
        0
    );
}

/// A shell that exits by itself must not leave its background jobs running (they would keep
/// the PTY open, and kill_all would no longer see them).
#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T4: its fake programs are shell scripts, or it looks programs up the Unix way"
)]
fn a_shell_that_exits_by_itself_takes_its_background_jobs_with_it() {
    let mut shell = Shell::spawn();
    let (shell_pid, job_pid) = shell.start_background_job();

    shell.type_line("exit");
    shell.next_exit();

    assert!(!is_alive(shell_pid), "the shell is still running");
    assert!(!is_alive(job_pid), "the background job outlived its shell");
}
