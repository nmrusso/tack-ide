use serde_json::json;
use sessions::{
    CloseSessionCommand, RestartSessionCommand, SessionError, SessionEvent, SessionStatus,
};

use crate::fakes::{fixture, output, status_json, terminal};

fn restart(id: &str) -> RestartSessionCommand {
    RestartSessionCommand {
        session_id: id.to_owned(),
        cols: 100,
        rows: 30,
    }
}

#[test]
fn an_exited_session_restarts_as_a_new_cli_session_in_a_new_terminal() {
    let mut fixture = fixture();
    let session = fixture.create(Some("Fix login"));
    fixture.exit(&session, &terminal(1), 1);
    fixture.drain();

    let view = fixture
        .handlers
        .restart_session
        .handle(restart(&session.id), output())
        .expect("restarted");

    let started = fixture.terminals.started();
    assert_eq!(started.len(), 2);
    let relaunch = &started[1];
    assert_eq!(relaunch.session_id.to_string(), session.id);
    assert_eq!(relaunch.name.as_deref(), Some("Fix login"));
    assert_eq!((relaunch.cols, relaunch.rows), (100, 30));
    assert_ne!(relaunch.provider_session_id, session.provider_session_id);
    assert_eq!(view.provider_session_id, relaunch.provider_session_id);
    assert_eq!(status_json(&view), json!({ "state": "running" }));
    assert_eq!(view.terminal_id, Some(terminal(2)));
    assert!(
        fixture.terminals.stopped().is_empty(),
        "nothing left to stop"
    );
    let changes: Vec<(SessionStatus, Option<String>)> = fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::StatusChanged(changed) => Some((
                changed.status,
                changed
                    .terminal
                    .map(|terminal| terminal.as_str().to_owned()),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(
        changes,
        [
            (SessionStatus::Starting, None),
            (SessionStatus::Running, Some(terminal(2))),
        ]
    );
}

#[test]
fn a_running_session_is_stopped_first_and_its_old_terminals_exit_is_ignored() {
    let fixture = fixture();
    let session = fixture.create(None);

    fixture
        .handlers
        .restart_session
        .handle(restart(&session.id), output())
        .expect("restarted");
    fixture.exit(&session, &terminal(1), 1);

    assert_eq!(fixture.terminals.stopped_ids(), [terminal(1)]);
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(status_json(&listed[0]), json!({ "state": "running" }));

    fixture.exit(&session, &terminal(2), 0);
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(
        status_json(&listed[0]),
        json!({ "state": "exited", "code": 0 })
    );
}

#[test]
fn a_failed_session_can_restart() {
    let fixture = fixture();
    *fixture.terminals.fail_next_start.lock().expect("lock") = Some(SessionError::launch_failed(
        sessions::LaunchFailure::spawn_failed("missing"),
    ));
    let session = fixture.create(None);

    let view = fixture
        .handlers
        .restart_session
        .handle(restart(&session.id), output())
        .expect("restarted");

    assert_eq!(status_json(&view), json!({ "state": "running" }));
}

#[test]
fn a_closed_session_cannot_restart() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: session.id.clone(),
        })
        .expect("closed");

    let result = fixture
        .handlers
        .restart_session
        .handle(restart(&session.id), output());

    assert_eq!(result, Err(SessionError::SessionClosed(session.id)));
    assert_eq!(fixture.terminals.started().len(), 1);
}
