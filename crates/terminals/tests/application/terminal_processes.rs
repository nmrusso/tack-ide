use terminals::{FindTerminalProcessQuery, ListTerminalProcessesQuery, TerminalProcessView};

use crate::fakes::{SESSION_ID, fixture, not_found, spawned};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_pid_of_a_running_terminals_process() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.run_as(0, 4242);

    let pid = fixture
        .handlers
        .find_terminal_process
        .handle(FindTerminalProcessQuery { terminal_id: id });

    assert_eq!(pid, Ok(Some(4242)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn no_pid_when_the_host_cannot_tell() {
    let fixture = fixture();
    let id = spawned(&fixture);

    let pid = fixture
        .handlers
        .find_terminal_process
        .handle(FindTerminalProcessQuery { terminal_id: id });

    assert_eq!(pid, Ok(None));
}

#[test]
fn an_unknown_terminal_has_no_process() {
    let fixture = fixture();
    let missing = "00000000-0000-4000-8000-000000000009";

    let pid = fixture
        .handlers
        .find_terminal_process
        .handle(FindTerminalProcessQuery {
            terminal_id: missing.to_owned(),
        });

    assert_eq!(pid, Err(not_found(missing)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn lists_the_running_terminals_with_a_known_process() {
    let fixture = fixture();
    let first = spawned(&fixture);
    let second = spawned(&fixture);
    let third = spawned(&fixture);
    fixture.host.run_as(0, 100);
    fixture.host.run_as(1, 200);
    fixture.host.run_as(2, 300);
    // The second one ended: its process is gone.
    fixture.host.exit(1, 0);

    let mut listed = fixture
        .handlers
        .list_terminal_processes
        .handle(ListTerminalProcessesQuery {});
    listed.sort_by_key(|process| process.pid);

    assert_eq!(
        listed,
        vec![
            TerminalProcessView {
                terminal_id: first,
                session_id: SESSION_ID.to_owned(),
                pid: 100,
            },
            TerminalProcessView {
                terminal_id: third,
                session_id: SESSION_ID.to_owned(),
                pid: 300,
            },
        ]
    );
    assert!(!listed.iter().any(|process| process.terminal_id == second));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_running_terminal_without_a_known_process_is_not_listed() {
    let fixture = fixture();
    spawned(&fixture);

    let listed = fixture
        .handlers
        .list_terminal_processes
        .handle(ListTerminalProcessesQuery {});

    assert!(listed.is_empty());
}
