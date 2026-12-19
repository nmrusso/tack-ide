use std::sync::{Arc, Mutex};
use std::time::Duration;

use runs::{
    AttachRunOutputCommand, ForgetRunCommand, ListRunsQuery, RecordRunExitCommand,
    RestartRunCommand, RunError, RunOutput, RunPortView, RunStatusView, RunView,
    SaveRunConfigurationCommand, StartRunCommand, StopAllRunsCommand, StopRunCommand, TerminalRef,
};

use test_support::{TIMEOUT, eventually};

use crate::fakes::{Fixture, WORKTREE, fixture, fixture_with_port_wait, t};

const OTHER_WORKTREE: &str = "/work/app/.claude/worktrees/m17";

fn with_dev_script(fixture: &Fixture) {
    for worktree in [WORKTREE, OTHER_WORKTREE] {
        fixture
            .sources
            .put_in(worktree, "package.json", r#"{"scripts": {"dev": "vite"}}"#);
    }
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
                default_port: 5173,
            }),
            url_pattern: None,
        })
        .expect("saved")
        .key
}

fn start_in(fixture: &Fixture, key: &str, worktree: &str) -> Result<RunView, RunError> {
    fixture.handlers.start_run.handle(StartRunCommand {
        project_id: fixture.project.to_string(),
        configuration_key: key.to_owned(),
        worktree: worktree.to_owned(),
        session_id: fixture.session.to_string(),
        subagent_id: None,
        cols: 120,
        rows: 30,
    })
}

fn start(fixture: &Fixture, key: &str) -> RunView {
    start_in(fixture, key, WORKTREE).expect("started")
}

fn runs(fixture: &Fixture) -> Vec<RunView> {
    fixture.handlers.list_runs.handle(ListRunsQuery {})
}

fn exit(fixture: &Fixture, terminal: &str, code: u32) -> bool {
    fixture
        .handlers
        .record_run_exit
        .handle(RecordRunExitCommand {
            terminal: TerminalRef::new(terminal),
            exit_code: code,
        })
}

#[derive(Default)]
struct Collected(Mutex<Vec<u8>>);

impl RunOutput for Collected {
    fn send(&self, chunk: Vec<u8>) {
        self.0.lock().expect("collected output").extend(chunk);
    }
}

impl Collected {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().expect("collected output").clone()).expect("UTF-8 output")
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_starts_its_command_in_a_terminal_of_the_session_in_the_worktree() {
    let mut fixture = fixture();
    with_dev_script(&fixture);

    let run = start(&fixture, "package:dev");

    assert_eq!(run.status, RunStatusView::Running);
    assert_eq!(run.name, "dev");
    assert_eq!(run.configuration_key, "package:dev");
    assert_eq!(run.worktree, WORKTREE);
    assert_eq!(run.session_id, fixture.session.to_string());
    assert_eq!(run.terminal_id.as_deref(), Some(t(1).as_str()));
    assert_eq!(run.port, None);
    assert_eq!(run.started_at, 1_000.0);
    let launch = &fixture.terminals.launches()[0];
    assert_eq!(launch.program, "/bin/sh");
    assert_eq!(launch.args, ["-c", "npm run dev"]);
    assert_eq!(launch.cwd.display().to_string(), WORKTREE);
    assert_eq!(launch.session_id, fixture.session);
    assert_eq!((launch.cols, launch.rows), (120, 30));
    let published = fixture
        .runs_changed
        .try_recv()
        .unwrap()
        .expect("runs changed");
    assert_eq!(published.runs.len(), 1);
    assert_eq!(runs(&fixture), [run]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn one_run_per_configuration_and_worktree_several_at_once() {
    let fixture = fixture();
    with_dev_script(&fixture);
    start(&fixture, "package:dev");

    let again = start_in(&fixture, "package:dev", WORKTREE);
    let respelled = start_in(&fixture, "package:dev", &format!("{WORKTREE}/./"));
    let elsewhere = start_in(&fixture, "package:dev", OTHER_WORKTREE);

    assert!(matches!(again, Err(RunError::AlreadyRunning { .. })));
    assert!(matches!(respelled, Err(RunError::AlreadyRunning { .. })));
    assert_eq!(elsewhere.expect("started").worktree, OTHER_WORKTREE);
    assert_eq!(runs(&fixture).len(), 2);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_subagent_s_run_names_it() {
    let fixture = fixture();
    with_dev_script(&fixture);

    let run = fixture
        .handlers
        .start_run
        .handle(StartRunCommand {
            project_id: fixture.project.to_string(),
            configuration_key: "package:dev".to_owned(),
            worktree: OTHER_WORKTREE.to_owned(),
            session_id: fixture.session.to_string(),
            subagent_id: Some("a1b2c3".to_owned()),
            cols: 80,
            rows: 24,
        })
        .expect("started");

    assert_eq!(run.subagent_id.as_deref(), Some("a1b2c3"));
    assert_eq!(run.session_id, fixture.session.to_string());
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn an_unknown_configuration_or_a_relative_worktree_is_refused() {
    let fixture = fixture();
    assert!(matches!(
        start_in(&fixture, "package:dev", WORKTREE),
        Err(RunError::ConfigurationNotFound(_))
    ));
    with_dev_script(&fixture);
    assert!(matches!(
        start_in(&fixture, "package:dev", "work/app"),
        Err(RunError::InvalidWorktree(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_default_port_when_free_else_the_next_free_one_never_another_run_s() {
    let fixture = fixture();
    let key = with_port_configuration(&fixture);

    let first = start(&fixture, &key);
    fixture.probe.take(5174);
    let second = start_in(&fixture, &key, OTHER_WORKTREE).expect("started");

    assert_eq!(first.port, Some(5173));
    assert_eq!(
        second.port,
        Some(5175),
        "5173 is the first run's, 5174 is taken"
    );
    let launches = fixture.terminals.launches();
    assert_eq!(launches[0].env, [("PORT".to_owned(), "5173".to_owned())]);
    assert_eq!(launches[1].env, [("PORT".to_owned(), "5175".to_owned())]);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn the_url_its_output_announces_is_recorded() {
    let mut fixture = fixture();
    with_dev_script(&fixture);
    let run = start(&fixture, "package:dev");
    fixture.runs_changed.try_recv().unwrap().expect("started");

    fixture
        .terminals
        .print(&t(1), "  VITE ready\n  Local:   http://local");
    fixture
        .terminals
        .print(&t(1), "host:\x1b[1m5173\x1b[22m/\n");

    assert_eq!(
        runs(&fixture)[0].url.as_deref(),
        Some("http://localhost:5173/")
    );
    let published = fixture
        .runs_changed
        .try_recv()
        .unwrap()
        .expect("url published");
    assert_eq!(published.runs[0].url(), Some("http://localhost:5173/"));
    assert_eq!(run.url, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_stopped_run_ends_stopped_and_one_that_exits_ends_exited() {
    let fixture = fixture();
    with_dev_script(&fixture);
    let key = with_port_configuration(&fixture);
    let dev = start(&fixture, "package:dev");
    let web = start(&fixture, &key);

    let stopping = fixture
        .handlers
        .stop_run
        .handle(StopRunCommand {
            run_id: dev.id.clone(),
        })
        .expect("stopping");
    fixture.clock.advance(Duration::from_secs(5));
    assert!(exit(&fixture, &t(1), 1));
    assert!(exit(&fixture, &t(2), 3));
    assert!(!exit(&fixture, &t(9), 0), "not a run's terminal");

    assert_eq!(stopping.status, RunStatusView::Stopping);
    assert_eq!(fixture.terminals.killed(), [t(1)]);
    let all = runs(&fixture);
    assert_eq!(all[0].status, RunStatusView::Stopped);
    assert_eq!(all[0].ended_at, Some(6_000.0));
    assert_eq!(all[1].id, web.id);
    assert_eq!(all[1].status, RunStatusView::Exited);
    assert_eq!(all[1].exit_code, Some(3));
    assert!(matches!(
        fixture
            .handlers
            .stop_run
            .handle(StopRunCommand { run_id: dev.id }),
        Err(RunError::NotRunning(_))
    ));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_restart_keeps_the_run_and_its_port_and_ignores_the_old_terminal() {
    // A wait no restart reaches: the port is free on the restart's second look.
    let fixture = fixture_with_port_wait(TIMEOUT);
    let key = with_port_configuration(&fixture);
    let run = start(&fixture, &key);
    fixture.terminals.print(&t(1), "http://localhost:5173/\n");
    // The old process still holds the port when the restart begins, and lets it go then.
    let asked_before = fixture.probe.times_asked(5173);
    fixture.probe.free_on_ask(5173, asked_before + 2);

    let restarted = fixture
        .handlers
        .restart_run
        .handle(RestartRunCommand {
            run_id: run.id.clone(),
            cols: 100,
            rows: 40,
        })
        .expect("restarted");

    assert_eq!(restarted.id, run.id);
    assert_eq!(restarted.port, Some(5173));
    assert_eq!(restarted.terminal_id.as_deref(), Some(t(2).as_str()));
    assert_eq!(restarted.status, RunStatusView::Running);
    assert_eq!(
        restarted.url, None,
        "the new process announces its URL again"
    );
    assert_eq!(fixture.terminals.killed(), [t(1)]);
    assert!(
        !exit(&fixture, &t(1), 1),
        "the old terminal's exit changes nothing"
    );
    assert_eq!(runs(&fixture)[0].status, RunStatusView::Running);
    assert_eq!(runs(&fixture).len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_restart_waiting_for_its_port_takes_it_once_the_old_process_exits() {
    let fixture = fixture_with_port_wait(Duration::from_secs(5));
    let key = with_port_configuration(&fixture);
    let run = start(&fixture, &key);
    fixture.probe.take(5173);
    let probe = fixture.probe.clone();
    let record_exit = fixture.handlers.record_run_exit.clone();
    let old_process = std::thread::spawn(move || {
        // Once the restart is waiting for the port, the old process lets it go and exits.
        let waiting = eventually(TIMEOUT, || probe.times_asked(5173) >= 2);
        probe.free(5173);
        record_exit.handle(RecordRunExitCommand {
            terminal: TerminalRef::new(t(1)),
            exit_code: 0,
        });
        waiting
    });

    let restarted = fixture
        .handlers
        .restart_run
        .handle(RestartRunCommand {
            run_id: run.id,
            cols: 80,
            rows: 24,
        })
        .expect("restarted");
    let waited = old_process.join().expect("old process");

    assert!(waited, "the restart never waited for its port");
    assert_eq!(restarted.port, Some(5173));
    assert_eq!(restarted.terminal_id.as_deref(), Some(t(2).as_str()));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_restart_whose_port_stays_taken_gets_another() {
    let fixture = fixture();
    let key = with_port_configuration(&fixture);
    let run = start(&fixture, &key);
    exit(&fixture, &t(1), 0);
    fixture.probe.take(5173);

    let restarted = fixture
        .handlers
        .restart_run
        .handle(RestartRunCommand {
            run_id: run.id,
            cols: 80,
            rows: 24,
        })
        .expect("restarted");

    assert_eq!(restarted.port, Some(5174));
    assert!(
        fixture.terminals.killed().is_empty(),
        "an ended run is not stopped"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn starting_an_ended_run_again_reuses_it() {
    let fixture = fixture();
    with_dev_script(&fixture);
    let run = start(&fixture, "package:dev");
    exit(&fixture, &t(1), 0);

    let again = start(&fixture, "package:dev");

    assert_eq!(again.id, run.id);
    assert_eq!(again.terminal_id.as_deref(), Some(t(2).as_str()));
    assert_eq!(runs(&fixture).len(), 1);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_process_that_cannot_start_leaves_the_run_failed() {
    let fixture = fixture();
    with_dev_script(&fixture);
    *fixture.terminals.fail.lock().unwrap() = Some("no such folder".to_owned());

    let run = start(&fixture, "package:dev");

    assert_eq!(run.status, RunStatusView::Failed);
    assert_eq!(run.terminal_id, None);
    assert!(run.failure.unwrap().contains("no such folder"));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn attached_output_gets_the_recent_output_then_the_live_one() {
    let fixture = fixture();
    with_dev_script(&fixture);
    let run = start(&fixture, "package:dev");
    fixture.terminals.print(&t(1), "one\n");
    let view = Arc::new(Collected::default());

    fixture
        .handlers
        .attach_run_output
        .handle(
            AttachRunOutputCommand {
                run_id: run.id.clone(),
            },
            view.clone(),
        )
        .expect("attached");
    fixture.terminals.print(&t(1), "two\n");

    assert_eq!(view.text(), "one\ntwo\n");

    // A second view takes over; the first gets nothing more.
    let second = Arc::new(Collected::default());
    fixture
        .handlers
        .attach_run_output
        .handle(
            AttachRunOutputCommand {
                run_id: run.id.clone(),
            },
            second.clone(),
        )
        .expect("attached");
    fixture.terminals.print(&t(1), "three\n");
    assert_eq!(view.text(), "one\ntwo\n");
    assert_eq!(second.text(), "one\ntwo\nthree\n");

    // After a restart, what the old process still prints is dropped.
    fixture
        .handlers
        .restart_run
        .handle(RestartRunCommand {
            run_id: run.id,
            cols: 80,
            rows: 24,
        })
        .expect("restarted");
    fixture.terminals.print(&t(1), "late\n");
    fixture.terminals.print(&t(2), "new\n");
    assert_eq!(second.text(), "one\ntwo\nthree\nnew\n");
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn only_an_ended_run_is_forgotten() {
    let mut fixture = fixture();
    with_dev_script(&fixture);
    let run = start(&fixture, "package:dev");
    let forget = |id: &str| {
        fixture.handlers.forget_run.handle(ForgetRunCommand {
            run_id: id.to_owned(),
        })
    };

    assert!(matches!(forget(&run.id), Err(RunError::StillRunning(_))));
    exit(&fixture, &t(1), 0);
    while let Ok(Some(_)) = fixture.runs_changed.try_recv() {}
    forget(&run.id).expect("forgotten");

    assert!(runs(&fixture).is_empty());
    assert!(
        fixture
            .runs_changed
            .try_recv()
            .unwrap()
            .expect("published")
            .runs
            .is_empty()
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn stop_all_stops_every_live_run_or_a_project_s() {
    let fixture = fixture();
    with_dev_script(&fixture);
    start(&fixture, "package:dev");
    start_in(&fixture, "package:dev", OTHER_WORKTREE).expect("started");
    exit(&fixture, &t(2), 0);

    let other_project = fixture.handlers.stop_all_runs.handle(StopAllRunsCommand {
        project_id: Some(projects::ProjectId::new().to_string()),
    });
    let stopped = fixture
        .handlers
        .stop_all_runs
        .handle(StopAllRunsCommand { project_id: None });

    assert_eq!(other_project.ok(), Some(0));
    assert_eq!(stopped.ok(), Some(1));
    assert_eq!(fixture.terminals.killed(), [t(1)]);
    assert_eq!(runs(&fixture)[0].status, RunStatusView::Stopping);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn stop_stop_all_and_restart_kill_the_terminal_and_go_on_when_the_kill_fails() {
    let fixture = fixture();
    with_dev_script(&fixture);
    let first = start(&fixture, "package:dev");
    let second = start_in(&fixture, "package:dev", OTHER_WORKTREE).expect("started");
    *fixture.terminals.fail_kill.lock().expect("fail kill") = true;

    let stopping = fixture
        .handlers
        .stop_run
        .handle(StopRunCommand { run_id: first.id })
        .expect("stopping although its process is gone");
    let restarted = fixture
        .handlers
        .restart_run
        .handle(RestartRunCommand {
            run_id: second.id,
            cols: 120,
            rows: 30,
        })
        .expect("restarted although its old process is gone");
    let stopped = fixture
        .handlers
        .stop_all_runs
        .handle(StopAllRunsCommand { project_id: None });

    assert_eq!(stopping.status, RunStatusView::Stopping);
    assert_eq!(restarted.status, RunStatusView::Running);
    assert_eq!(restarted.terminal_id.as_deref(), Some(t(3).as_str()));
    assert_eq!(stopped.ok(), Some(1), "only the restarted run was running");
    assert_eq!(fixture.terminals.killed(), [t(1), t(2), t(3)]);
    assert!(
        runs(&fixture)
            .iter()
            .all(|run| run.status == RunStatusView::Stopping)
    );
}
