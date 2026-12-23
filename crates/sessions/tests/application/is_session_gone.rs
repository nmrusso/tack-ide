//! Whether nothing can bring a session back (other modules then drop what they keep of it).

use sessions::{
    CloseSessionCommand, DeleteSessionSetCommand, IsSessionGoneQuery, SaveSessionForLaterCommand,
    SessionId,
};

use crate::fakes::{Fixture, fixture};

fn is_gone(fixture: &Fixture, session_id: &str) -> bool {
    fixture.handlers.is_session_gone.handle(IsSessionGoneQuery {
        session_id: SessionId::parse(session_id).expect("id"),
        project_id: fixture.project,
    })
}

#[test]
fn an_open_session_is_not_gone_and_a_closed_one_is() {
    let fixture = fixture();
    let session = fixture.create(None);
    assert!(!is_gone(&fixture, &session.id));

    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: session.id.clone(),
        })
        .expect("closed");
    assert!(is_gone(&fixture, &session.id));
    assert!(is_gone(&fixture, &SessionId::new().to_string()));
}

#[test]
fn a_closed_session_is_gone_only_once_no_set_holds_it() {
    let fixture = fixture();
    let session = fixture.create(None);
    let set = fixture
        .handlers
        .save_session_for_later
        .handle(SaveSessionForLaterCommand {
            session_id: session.id.clone(),
        })
        .expect("saved for later");
    assert!(!is_gone(&fixture, &session.id));

    fixture
        .handlers
        .delete_session_set
        .handle(DeleteSessionSetCommand { set_id: set.id })
        .expect("deleted");
    assert!(is_gone(&fixture, &session.id));
}
