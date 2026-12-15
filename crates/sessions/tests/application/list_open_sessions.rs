use sessions::{CloseSessionCommand, ListOpenSessionsQuery};

use crate::fakes::fixture;

#[test]
fn lists_the_open_sessions_in_tab_order_without_the_closed_ones() {
    let fixture = fixture();
    let first = fixture.create(Some("one"));
    let second = fixture.create(Some("two"));
    let third = fixture.create(Some("three"));
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: second.id,
        })
        .expect("closed");

    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(ListOpenSessionsQuery {});

    assert_eq!(
        listed
            .iter()
            .map(|session| session.id.clone())
            .collect::<Vec<_>>(),
        vec![first.id, third.id]
    );
}

#[test]
fn nothing_is_open_at_first() {
    let fixture = fixture();

    assert!(
        fixture
            .handlers
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
            .is_empty()
    );
}
