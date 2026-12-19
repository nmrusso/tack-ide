use runs::{ListRunsQuery, RunStatusView, SaveRunConfigurationCommand, StartRunCommand};
use shared::{BroadcastEventBus, EventBus};
use terminals::{TerminalExited, TerminalId};
use test_support::{TIMEOUT, eventually};

use crate::fakes::{WORKTREE, fixture};

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T5: Unix paths in the test or in what it checks"
)]
fn a_run_s_terminal_that_exits_ends_the_run() {
    let runtime = tauri::async_runtime::handle();
    let _subscribers_run_on = runtime.inner().enter();
    let fixture = fixture();
    let exits = BroadcastEventBus::<TerminalExited>::default();
    fixture
        .handlers
        .start_event_handlers(&exits)
        .expect("started on Tauri's runtime");
    let key = fixture
        .handlers
        .save_run_configuration
        .handle(SaveRunConfigurationCommand {
            project_id: fixture.project.to_string(),
            key: None,
            name: "check".to_owned(),
            command: "true".to_owned(),
            cwd: String::new(),
            env: Vec::new(),
            port: None,
            url_pattern: None,
        })
        .expect("saved")
        .key;
    let run = fixture
        .handlers
        .start_run
        .handle(StartRunCommand {
            project_id: fixture.project.to_string(),
            configuration_key: key,
            worktree: WORKTREE.to_owned(),
            session_id: fixture.session.to_string(),
            subagent_id: None,
            cols: 80,
            rows: 24,
        })
        .expect("started");
    let terminal = run.terminal_id.expect("a terminal");

    exits.publish(TerminalExited {
        terminal_id: TerminalId::parse(&terminal).expect("a terminal id"),
        session_id: fixture.session,
        exit_code: 0,
    });

    assert!(eventually(TIMEOUT, || {
        fixture.handlers.list_runs.handle(ListRunsQuery {})[0].status == RunStatusView::Exited
    }));
}
