use sessions::{CloseSessionCommand, SessionClosed, SessionEvent, SessionId};

use crate::fakes::{fixture, terminal};

fn close(id: &str) -> CloseSessionCommand {
    CloseSessionCommand {
        session_id: id.to_owned(),
    }
}

#[test]
fn closing_a_running_session_stops_its_terminal_and_publishes_it() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    fixture
        .handlers
        .close_session
        .handle(close(&session.id))
        .expect("closed");

    assert_eq!(fixture.terminals.stopped_ids(), [terminal(1)]);
    assert_eq!(
        fixture.drain(),
        vec![SessionEvent::Closed(SessionClosed {
            session_id: SessionId::parse(&session.id).expect("id"),
            project_id: fixture.project,
        })]
    );
    assert!(fixture.open_ids().is_empty());
}

#[test]
fn closing_twice_does_nothing_the_second_time() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture
        .handlers
        .close_session
        .handle(close(&session.id))
        .expect("closed");
    fixture.drain();

    fixture
        .handlers
        .close_session
        .handle(close(&session.id))
        .expect("closed again");

    assert!(fixture.drain().is_empty());
    assert_eq!(fixture.terminals.stopped().len(), 1);
}

#[test]
fn closing_an_exited_session_stops_nothing() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.exit(&session, &terminal(1), 0);

    fixture
        .handlers
        .close_session
        .handle(close(&session.id))
        .expect("closed");

    assert!(fixture.terminals.stopped().is_empty());
}

#[test]
fn a_closed_session_ignores_its_terminals_exit() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture
        .handlers
        .close_session
        .handle(close(&session.id))
        .expect("closed");
    fixture.drain();

    fixture.exit(&session, &terminal(1), 1);

    assert!(fixture.drain().is_empty());
}

#[test]
fn a_session_shows_its_live_terminal_until_its_cli_exits() {
    let fixture = fixture();
    let session = fixture.create(None);
    let listed = |fixture: &crate::fakes::Fixture| {
        fixture
            .handlers
            .list_open_sessions
            .handle(sessions::ListOpenSessionsQuery {})
    };
    assert_eq!(listed(&fixture)[0].terminal_id, Some(terminal(1)));

    fixture.exit(&session, &terminal(1), 0);

    assert_eq!(listed(&fixture)[0].terminal_id, None);
}
