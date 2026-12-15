//! The project a session belongs to, by id (other modules ask it on every tool call).

use sessions::{FindSessionProjectQuery, SessionId};

use crate::fakes::fixture;

#[test]
fn a_session_belongs_to_the_project_it_was_created_in() {
    let fixture = fixture();
    let session = fixture.create(None);

    let found = fixture
        .handlers
        .find_session_project
        .handle(FindSessionProjectQuery {
            session_id: SessionId::parse(&session.id).expect("id"),
        });

    assert_eq!(found, Some(fixture.project));
}

#[test]
fn an_unknown_session_has_no_project() {
    let fixture = fixture();

    let found = fixture
        .handlers
        .find_session_project
        .handle(FindSessionProjectQuery {
            session_id: SessionId::new(),
        });

    assert_eq!(found, None);
}
