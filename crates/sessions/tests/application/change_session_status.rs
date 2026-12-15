use serde_json::json;
use sessions::{
    ChangeSessionStatusCommand, SessionError, SessionEvent, SessionId, SessionStatus,
    SessionStatusChanged,
};

use crate::fakes::{fixture, status_json, terminal};

#[test]
fn the_exit_of_its_terminal_marks_the_session_exited_with_the_code() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    fixture.exit(&session, &terminal(1), 3);

    assert_eq!(
        fixture.drain(),
        vec![SessionEvent::StatusChanged(SessionStatusChanged {
            session_id: SessionId::parse(&session.id).expect("id"),
            status: SessionStatus::Exited { code: 3 },
            terminal: None,
        })]
    );
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(
        status_json(&listed[0]),
        json!({ "state": "exited", "code": 3 })
    );
    assert_eq!(listed[0].terminal_id, None);
}

#[test]
fn the_exit_of_a_terminal_that_is_not_its_own_is_ignored() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    fixture.exit(&session, "someone-else", 3);

    assert!(fixture.drain().is_empty());
}

#[test]
fn a_status_for_an_unknown_session_is_not_found() {
    let fixture = fixture();
    let unknown = SessionId::new();

    let result = fixture
        .handlers
        .change_session_status
        .handle(ChangeSessionStatusCommand {
            session_id: unknown,
            status: SessionStatus::Exited { code: 0 },
            terminal_id: Some(terminal(1)),
        });

    assert_eq!(result, Err(SessionError::SessionNotFound(unknown)));
}
