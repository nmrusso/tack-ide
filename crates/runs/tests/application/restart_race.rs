//! Restart and start racing each other: one live terminal per run, none orphaned, and no port
//! wait under the registry lock.

use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use runs::{
    ListRunsQuery, RecordRunExitCommand, RestartRunCommand, RunError, RunPortView, RunStatusView,
    RunView, SaveRunConfigurationCommand, StartRunCommand, StopRunCommand, TerminalRef,
};

use test_support::{TIMEOUT, eventually};

use crate::fakes::{ANY_FREE_PORT, Fixture, WORKTREE, fixture, fixture_with_port_wait, t};

const OTHER_WORKTREE: &str = "/work/app/.claude/worktrees/m17";
const PORT: u16 = 5173;

/// Long enough that a port wait only ends when the test frees the port.
fn waiting_fixture() -> Fixture {
    fixture_with_port_wait(Duration::from_secs(5))
}

/// A user configuration `web` with a `PORT` variable (default 5173); its key.
fn with_port_configuration(fixture: &Fixture) -> String {
    fixture
        .handlers
        .save_run_configuration
        .handle(SaveRunConfigurationCommand {
            project_id: fixture.project.to_string(),
            key: None,
            name: "web".to_owned(),
            command: "node server.js".to_owned(),
            cwd: String::new(),
            env: Vec::new(),
            port: Some(RunPortView {
                var: "PORT".to_owned(),
                default_port: PORT,
            }),
            url_pattern: None,
        })
        .expect("saved")
        .key
}

fn start_command(fixture: &Fixture, key: &str, worktree: &str) -> StartRunCommand {
    StartRunCommand {
        project_id: fixture.project.to_string(),
        configuration_key: key.to_owned(),
        worktree: worktree.to_owned(),
        session_id: fixture.session.to_string(),
        subagent_id: None,
        cols: 80,
        rows: 24,
    }
}

fn start_in(fixture: &Fixture, key: &str, worktree: &str) -> Result<RunView, RunError> {
    fixture
        .handlers
        .start_run
        .handle(start_command(fixture, key, worktree))
}

fn restart_command(run: &RunView) -> RestartRunCommand {
    RestartRunCommand {
        run_id: run.id.clone(),
        cols: 80,
        rows: 24,
    }
}

fn the_run(fixture: &Fixture, id: &str) -> RunView {
    fixture
        .handlers
        .list_runs
        .handle(ListRunsQuery {})
        .into_iter()
        .find(|run| run.id == id)
        .expect("listed")
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn two_racing_restarts_spawn_one_terminal_and_refuse_the_other() {
    let fixture = waiting_fixture();
    let key = with_port_configuration(&fixture);
    let run = start_in(&fixture, &key, WORKTREE).expect("started");
    // The old process holds its port until the test lets it go: both restarts overlap.
    fixture.probe.take(PORT);
    let barrier = Arc::new(Barrier::new(2));
    let restarts: Vec<_> = (0..2)
        .map(|_| {
            let handler = fixture.handlers.restart_run.clone();
            let barrier = barrier.clone();
            let command = restart_command(&run);
            thread::spawn(move || {
                barrier.wait();
                handler.handle(command)
            })
        })
        .collect();

    let one_refused = eventually(TIMEOUT, || {
        restarts.iter().any(thread::JoinHandle::is_finished)
    });
    fixture.probe.free(PORT);
    let results: Vec<_> = restarts
        .into_iter()
        .map(|restart| restart.join().expect("no panic"))
        .collect();

    assert!(one_refused, "the second restart is refused at once");
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(
        results
            .iter()
            .any(|result| matches!(result, Err(RunError::Restarting(_)))),
        "{results:?}"
    );
    assert_eq!(
        fixture.terminals.launches().len(),
        2,
        "the start and one restart"
    );
    assert_eq!(
        fixture.terminals.killed(),
        [t(1)],
        "no terminal is orphaned"
    );
    let now = the_run(&fixture, &run.id);
    assert_eq!(now.status, RunStatusView::Running);
    assert_eq!(now.terminal_id.as_deref(), Some(t(2).as_str()));
    assert_eq!(now.port, Some(PORT));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_restart_in_flight_refuses_start_and_stop() {
    let fixture = waiting_fixture();
    let key = with_port_configuration(&fixture);
    let run = start_in(&fixture, &key, WORKTREE).expect("started");
    fixture.probe.take(PORT);
    let handler = fixture.handlers.restart_run.clone();
    let command = restart_command(&run);
    let restart = thread::spawn(move || handler.handle(command));
    assert!(eventually(TIMEOUT, || {
        the_run(&fixture, &run.id).status == RunStatusView::Restarting
    }));

    let started = start_in(&fixture, &key, WORKTREE);
    let stopped = fixture
        .handlers
        .stop_run
        .handle(StopRunCommand { run_id: run.id });
    let forgotten_exit = fixture
        .handlers
        .record_run_exit
        .handle(RecordRunExitCommand {
            terminal: TerminalRef::new(t(1)),
            exit_code: 1,
        });
    fixture.probe.free(PORT);
    let restarted = restart.join().expect("no panic").expect("restarted");

    assert!(
        matches!(started, Err(RunError::Restarting(_))),
        "{started:?}"
    );
    assert!(
        matches!(stopped, Err(RunError::Restarting(_))),
        "{stopped:?}"
    );
    assert!(
        !forgotten_exit,
        "the old terminal's exit does not end a restarting run"
    );
    assert_eq!(restarted.status, RunStatusView::Running);
    assert_eq!(restarted.terminal_id.as_deref(), Some(t(2).as_str()));
    assert_eq!(fixture.terminals.launches().len(), 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_restart_with_no_port_to_give_ends_failed_not_restarting() {
    let fixture = fixture();
    let key = with_port_configuration(&fixture);
    let run = start_in(&fixture, &key, WORKTREE).expect("started");
    // Its default, the hundred after it, and the one the system would give.
    for port in (PORT..=PORT + 100).chain([ANY_FREE_PORT]) {
        fixture.probe.take(port);
    }

    let restarted = fixture.handlers.restart_run.handle(restart_command(&run));

    assert!(
        matches!(restarted, Err(RunError::NoFreePort(_))),
        "{restarted:?}"
    );
    let now = the_run(&fixture, &run.id);
    assert_eq!(now.status, RunStatusView::Failed);
    assert_eq!(now.terminal_id, None);
    assert_eq!(fixture.terminals.killed(), [t(1)]);
    assert_eq!(fixture.terminals.launches().len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_start_waiting_for_its_port_does_not_hold_the_registry() {
    let fixture = waiting_fixture();
    let key = with_port_configuration(&fixture);
    let first = start_in(&fixture, &key, WORKTREE).expect("started");
    let other = start_in(&fixture, &key, OTHER_WORKTREE).expect("started");
    assert_eq!(
        (first.port, other.port),
        (Some(PORT), Some(PORT + 1)),
        "two runs, two ports"
    );
    fixture
        .handlers
        .record_run_exit
        .handle(RecordRunExitCommand {
            terminal: TerminalRef::new(t(1)),
            exit_code: 0,
        });
    // The ended run's old process still holds its port: starting it again waits for it.
    fixture.probe.take(PORT);
    let asked_before = fixture.probe.times_asked(PORT);
    let handler = fixture.handlers.start_run.clone();
    let command = start_command(&fixture, &key, WORKTREE);
    let start = thread::spawn(move || handler.handle(command));
    assert!(eventually(TIMEOUT, || fixture.probe.times_asked(PORT) > asked_before));

    let listed = fixture.handlers.list_runs.handle(ListRunsQuery {});
    let stopped = fixture
        .handlers
        .stop_run
        .handle(StopRunCommand { run_id: other.id });
    let still_waiting = !start.is_finished();
    fixture.probe.free(PORT);
    let started = start.join().expect("no panic").expect("started");

    assert_eq!(listed.len(), 2);
    assert_eq!(stopped.expect("stopping").status, RunStatusView::Stopping);
    assert!(
        still_waiting,
        "list and stop answered while the start waited for its port"
    );
    assert_eq!(started.id, first.id);
    assert_eq!(started.port, Some(PORT));
}
