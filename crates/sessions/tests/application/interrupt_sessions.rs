//! Quitting the app: live sessions are saved `Interrupted` before their terminals are killed,
//! so those terminals' exits do not mark them exited (TECHNICAL.md §4.2).

use serde_json::json;
use sessions::{ChangeSessionStatusCommand, SessionEvent, SessionId, SessionStatus};

use crate::fakes::{fixture, status_json, terminal};

#[test]
fn quitting_interrupts_the_live_sessions_and_the_kill_of_their_terminals_changes_nothing() {
    let mut fixture = fixture();
    let live = fixture.create(None);
    let exited = fixture.create(None);
    fixture.exit(&exited, &terminal(2), 0);
    fixture.drain();

    let interrupted = fixture.quit();
    // The terminals are killed afterwards: the live one's exit is reported as usual.
    fixture
        .handlers
        .change_session_status
        .handle(ChangeSessionStatusCommand {
            session_id: SessionId::parse(&live.id).expect("uuid"),
            status: SessionStatus::Exited { code: 1 },
            terminal_id: Some(terminal(1)),
        })
        .expect("reported");

    assert_eq!(interrupted, 1);
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(listed.len(), 2, "quitting closes nothing");
    assert_eq!(status_json(&listed[0]), json!({ "state": "interrupted" }));
    assert_eq!(
        status_json(&listed[1]),
        json!({ "state": "exited", "code": 0 })
    );
    let statuses: Vec<SessionStatus> = fixture
        .drain()
        .into_iter()
        .filter_map(|event| match event {
            SessionEvent::StatusChanged(changed) => Some(changed.status),
            _ => None,
        })
        .collect();
    assert_eq!(statuses, [SessionStatus::Interrupted]);
}

#[test]
fn quitting_twice_interrupts_nothing_more() {
    let fixture = fixture();
    fixture.create(None);

    assert_eq!(fixture.quit(), 1);
    assert_eq!(fixture.quit(), 0);
}
