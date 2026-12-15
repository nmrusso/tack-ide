use sessions::{
    CloseSessionCommand, RenameSessionCommand, SessionError, SessionEvent, SessionName,
    SessionRenamed,
};

use crate::fakes::fixture;

fn rename(id: &str, name: &str) -> RenameSessionCommand {
    RenameSessionCommand {
        session_id: id.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn renames_a_session_and_publishes_it() {
    let mut fixture = fixture();
    let session = fixture.create(None);
    fixture.drain();

    let view = fixture
        .handlers
        .rename_session
        .handle(rename(&session.id, "  Review PR "))
        .expect("renamed");

    assert_eq!(view.name.as_deref(), Some("Review PR"));
    assert_eq!(
        fixture.drain(),
        vec![SessionEvent::Renamed(SessionRenamed {
            session_id: sessions::SessionId::parse(&session.id).expect("id"),
            name: SessionName::new("Review PR").expect("valid"),
        })]
    );
}

#[test]
fn the_same_name_again_publishes_nothing() {
    let mut fixture = fixture();
    let session = fixture.create(Some("Review"));
    fixture.drain();

    fixture
        .handlers
        .rename_session
        .handle(rename(&session.id, "Review"))
        .expect("renamed");

    assert!(fixture.drain().is_empty());
}

#[test]
fn an_empty_or_too_long_name_is_rejected() {
    let fixture = fixture();
    let session = fixture.create(Some("Keep"));

    let empty = fixture
        .handlers
        .rename_session
        .handle(rename(&session.id, "  "));
    let long = fixture
        .handlers
        .rename_session
        .handle(rename(&session.id, &"x".repeat(61)));

    assert_eq!(empty, Err(SessionError::EmptyName));
    assert_eq!(long, Err(SessionError::NameTooLong { max: 60 }));
    let listed = fixture
        .handlers
        .list_open_sessions
        .handle(sessions::ListOpenSessionsQuery {});
    assert_eq!(listed[0].name.as_deref(), Some("Keep"));
}

#[test]
fn a_closed_session_cannot_be_renamed() {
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
        .rename_session
        .handle(rename(&session.id, "Late"));

    assert_eq!(result, Err(SessionError::SessionClosed(session.id)));
}

#[test]
fn an_unknown_or_malformed_session_is_rejected() {
    let fixture = fixture();
    let unknown = sessions::SessionId::new().to_string();

    assert_eq!(
        fixture
            .handlers
            .rename_session
            .handle(rename(&unknown, "x")),
        Err(SessionError::SessionNotFound(
            sessions::SessionId::parse(&unknown).expect("uuid")
        ))
    );
    assert_eq!(
        fixture.handlers.rename_session.handle(rename("nope", "x")),
        Err(SessionError::InvalidId("nope".to_owned()))
    );
}
