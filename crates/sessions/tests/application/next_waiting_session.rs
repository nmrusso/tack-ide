use sessions::{NextWaitingSessionQuery, SessionActivity, SessionError, SessionView, WaitReason};

use crate::fakes::{Fixture, fixture};

fn next(fixture: &Fixture, active: Option<&SessionView>) -> Option<String> {
    fixture
        .handlers
        .next_waiting_session
        .handle(NextWaitingSessionQuery {
            active_session_id: active.map(|session| session.id.clone()),
        })
        .expect("query")
}

fn wait(fixture: &Fixture, session: &SessionView) {
    fixture.report(session, SessionActivity::Waiting(WaitReason::Permission));
}

#[test]
fn the_next_waiting_session_after_the_active_one_in_tab_order_wrapping_around() {
    let fixture = fixture();
    let [first, second, third, fourth] = std::array::from_fn(|_| fixture.create(None));
    wait(&fixture, &first);
    wait(&fixture, &third);

    assert_eq!(next(&fixture, Some(&first)), Some(third.id.clone()));
    assert_eq!(next(&fixture, Some(&second)), Some(third.id.clone()));
    assert_eq!(next(&fixture, Some(&third)), Some(first.id.clone()));
    assert_eq!(next(&fixture, Some(&fourth)), Some(first.id));
}

#[test]
fn without_an_active_session_it_starts_at_the_first_tab() {
    let fixture = fixture();
    let [_first, second, third] = std::array::from_fn(|_| fixture.create(None));
    wait(&fixture, &third);
    wait(&fixture, &second);

    assert_eq!(next(&fixture, None), Some(second.id));
}

#[test]
fn none_when_only_the_active_session_waits_or_none_does() {
    let fixture = fixture();
    let first = fixture.create(None);
    let second = fixture.create(None);

    assert_eq!(next(&fixture, Some(&first)), None);
    wait(&fixture, &first);
    assert_eq!(next(&fixture, Some(&first)), None);
    assert_eq!(next(&fixture, Some(&second)), Some(first.id));
}

#[test]
fn follows_the_tab_order_not_the_creation_order() {
    let fixture = fixture();
    let first = fixture.create(None);
    let second = fixture.create(None);
    let third = fixture.create(None);
    fixture
        .handlers
        .reorder_sessions
        .handle(sessions::ReorderSessionsCommand {
            session_ids: vec![third.id.clone(), first.id.clone(), second.id.clone()],
        })
        .expect("reordered");
    wait(&fixture, &second);
    wait(&fixture, &third);

    assert_eq!(next(&fixture, Some(&first)), Some(second.id));
}

#[test]
fn an_invalid_active_id_is_rejected() {
    let fixture = fixture();

    let result = fixture
        .handlers
        .next_waiting_session
        .handle(NextWaitingSessionQuery {
            active_session_id: Some("nope".to_owned()),
        });

    assert_eq!(result, Err(SessionError::InvalidId("nope".to_owned())));
}
