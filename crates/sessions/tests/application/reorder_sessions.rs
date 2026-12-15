use sessions::{CloseSessionCommand, ReorderSessionsCommand, SessionError, SessionId};

use crate::fakes::fixture;

fn reorder(ids: &[&str]) -> ReorderSessionsCommand {
    ReorderSessionsCommand {
        session_ids: ids.iter().map(|id| (*id).to_owned()).collect(),
    }
}

#[test]
fn the_listed_sessions_swap_among_their_positions() {
    let fixture = fixture();
    let a = fixture.create(Some("a")).id;
    let b = fixture.create(Some("b")).id;
    let c = fixture.create(Some("c")).id;
    let d = fixture.create(Some("d")).id;

    let reordered = fixture
        .handlers
        .reorder_sessions
        .handle(reorder(&[&c, &a]))
        .expect("reordered");

    let ids: Vec<String> = reordered.iter().map(|session| session.id.clone()).collect();
    assert_eq!(ids, vec![c.clone(), b.clone(), a.clone(), d.clone()]);
    assert_eq!(
        reordered
            .iter()
            .map(|session| session.tab_order)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(fixture.open_ids(), vec![c, b, a, d]);
}

#[test]
fn the_full_list_in_a_new_order_is_that_order() {
    let fixture = fixture();
    let a = fixture.create(None).id;
    let b = fixture.create(None).id;
    let c = fixture.create(None).id;

    fixture
        .handlers
        .reorder_sessions
        .handle(reorder(&[&b, &c, &a]))
        .expect("reordered");

    assert_eq!(fixture.open_ids(), vec![b, c, a]);
}

#[test]
fn a_session_listed_twice_is_rejected() {
    let fixture = fixture();
    let a = fixture.create(None).id;

    let result = fixture.handlers.reorder_sessions.handle(reorder(&[&a, &a]));

    assert_eq!(result, Err(SessionError::DuplicateSession(a)));
}

#[test]
fn unknown_or_closed_sessions_are_rejected() {
    let fixture = fixture();
    let a = fixture.create(None).id;
    let b = fixture.create(None).id;
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: b.clone(),
        })
        .expect("closed");
    let unknown = SessionId::new().to_string();

    assert_eq!(
        fixture
            .handlers
            .reorder_sessions
            .handle(reorder(&[&unknown, &a])),
        Err(SessionError::SessionNotFound(
            SessionId::parse(&unknown).expect("uuid")
        ))
    );
    assert_eq!(
        fixture.handlers.reorder_sessions.handle(reorder(&[&b, &a])),
        Err(SessionError::SessionClosed(b))
    );
}
