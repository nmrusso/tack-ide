use std::collections::HashSet;

use shared::{Id, SharedError};

struct Session;
type SessionId = Id<Session>;

#[test]
fn new_ids_are_unique() {
    let ids: HashSet<SessionId> = (0..1_000).map(|_| SessionId::new()).collect();
    assert_eq!(ids.len(), 1_000);
}

#[test]
fn an_id_round_trips_through_its_text_form() {
    let id = SessionId::new();
    let parsed: SessionId = id.to_string().parse().expect("valid id");
    assert_eq!(parsed, id);
}

#[test]
fn parsing_garbage_is_an_invalid_id_error() {
    let error = SessionId::parse("not-an-id").expect_err("must fail");
    assert_eq!(
        error,
        SharedError::InvalidId {
            value: "not-an-id".into()
        }
    );
}

#[test]
fn ids_are_ordered_by_creation() {
    let first = SessionId::new();
    let second = SessionId::new();
    assert!(first < second);
}

#[test]
fn the_session_id_keeps_the_uuid_text_form_stored_and_sent_to_the_ui() {
    let stored = "0192f0c0-0000-7000-8000-00000000abcd";
    let id = shared::SessionId::parse(stored).expect("a stored session id");
    assert_eq!(id.to_string(), stored);
}
