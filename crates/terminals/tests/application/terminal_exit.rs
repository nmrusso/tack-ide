//! An exited terminal leaves neither its record nor its output count behind; only its id is
//! remembered (a bounded number of them), so a late call on it is told it no longer runs.

use terminals::{
    CountTerminalOutputQuery, FindTerminalDirectoryQuery, FindTerminalProcessQuery,
    KillTerminalCommand, ListTerminalProcessesQuery, ResizeTerminalCommand, WriteTerminalCommand,
};

use crate::fakes::{fixture, not_found, not_running, spawned};

/// How many exited terminals the module remembers (the oldest is forgotten first).
const REMEMBERED_EXITS: usize = 256;

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_exited_terminal_is_forgotten_with_its_output_count() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.run_as(0, 100);
    fixture.host.print(0, b"bye");

    fixture.host.exit(0, 0);

    // The output count is gone: counting answers from the counters alone.
    let counted = fixture
        .handlers
        .count_terminal_output
        .handle(CountTerminalOutputQuery {
            terminal_id: id.clone(),
        });
    assert_eq!(counted, Err(not_found(&id)));
    // The record is gone: no running process is listed for it.
    assert!(
        fixture
            .handlers
            .list_terminal_processes
            .handle(ListTerminalProcessesQuery {})
            .is_empty()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_late_call_on_an_exited_terminal_is_told_it_no_longer_runs() {
    let fixture = fixture();
    let id = spawned(&fixture);
    fixture.host.run_as(0, 100);
    fixture.host.move_to(0, "/work");

    fixture.host.exit(0, 0);

    let killed = fixture.handlers.kill_terminal.handle(KillTerminalCommand {
        terminal_id: id.clone(),
    });
    assert_eq!(killed, Ok(()));
    let written = fixture
        .handlers
        .write_terminal
        .handle(WriteTerminalCommand {
            terminal_id: id.clone(),
            data: "x".to_owned(),
        });
    assert_eq!(written, Err(not_running(&id)));
    let resized = fixture
        .handlers
        .resize_terminal
        .handle(ResizeTerminalCommand {
            terminal_id: id.clone(),
            cols: 100,
            rows: 30,
        });
    assert_eq!(resized, Err(not_running(&id)));
    let pid = fixture
        .handlers
        .find_terminal_process
        .handle(FindTerminalProcessQuery {
            terminal_id: id.clone(),
        });
    assert_eq!(pid, Ok(None));
    let directory = fixture
        .handlers
        .find_terminal_directory
        .handle(FindTerminalDirectoryQuery { terminal_id: id });
    assert_eq!(directory, Ok(None));
    assert!(fixture.host.calls().is_empty());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn only_the_latest_exits_are_remembered() {
    let fixture = fixture();
    let ids: Vec<String> = (0..=REMEMBERED_EXITS).map(|_| spawned(&fixture)).collect();

    for index in 0..ids.len() {
        fixture.host.exit(index, 0);
    }

    let write = |id: &String| {
        fixture
            .handlers
            .write_terminal
            .handle(WriteTerminalCommand {
                terminal_id: id.clone(),
                data: "x".to_owned(),
            })
    };
    let oldest = &ids[0];
    assert_eq!(write(oldest), Err(not_found(oldest)));
    let second = &ids[1];
    assert_eq!(write(second), Err(not_running(second)));
    let latest = &ids[REMEMBERED_EXITS];
    assert_eq!(write(latest), Err(not_running(latest)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_repeated_exit_report_is_ignored() {
    let mut fixture = fixture();
    let id = spawned(&fixture);
    let _other = spawned(&fixture);

    fixture.host.exit(0, 0);
    fixture.host.exit(0, 0);

    assert!(fixture.exits.try_recv().expect("open bus").is_some());
    assert_eq!(fixture.exits.try_recv().expect("open bus"), None);
    let written = fixture
        .handlers
        .write_terminal
        .handle(WriteTerminalCommand {
            terminal_id: id.clone(),
            data: "x".to_owned(),
        });
    assert_eq!(written, Err(not_running(&id)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn other_terminals_keep_their_record_and_count() {
    let fixture = fixture();
    let _ended = spawned(&fixture);
    let alive = spawned(&fixture);
    fixture.host.print(1, b"abc");

    fixture.host.exit(0, 0);

    let counted = fixture
        .handlers
        .count_terminal_output
        .handle(CountTerminalOutputQuery { terminal_id: alive });
    assert_eq!(counted, Ok(3));
}
