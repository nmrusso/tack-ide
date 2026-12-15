//! `typeIntoSession` (the UI's) is `SendToSession` with `submit: false`.

use sessions::{
    CloseSessionCommand, InputBlocker, SendToSessionCommand, SessionError, SessionId,
    TypeIntoSessionCommand,
};

use crate::fakes::{Fixture, fixture, terminal};

fn type_into(id: &str, text: &str) -> TypeIntoSessionCommand {
    TypeIntoSessionCommand {
        session_id: id.to_owned(),
        text: text.to_owned(),
    }
}

fn type_text(fixture: &Fixture, id: &str, text: &str) -> Result<(), SessionError> {
    let command = SendToSessionCommand::try_from(type_into(id, text))?;
    fixture.handlers.send_to_session.handle(command).map(|_| ())
}

#[test]
fn it_is_a_send_to_the_session_that_is_never_submitted() {
    let id = SessionId::new();

    assert_eq!(
        SendToSessionCommand::try_from(type_into(&id.to_string(), "/review ")),
        Ok(SendToSessionCommand {
            session_id: id,
            text: "/review ".to_owned(),
            submit: false,
        })
    );
}

#[test]
fn a_session_id_that_is_not_one_is_invalid_input() {
    assert_eq!(
        SendToSessionCommand::try_from(type_into("nope", "/x ")),
        Err(SessionError::InvalidId("nope".to_owned()))
    );
}

#[test]
fn text_is_pasted_into_the_sessions_terminal_without_submitting() {
    let fixture = fixture();
    let session = fixture.create(None);

    type_text(&fixture, &session.id, "/review ").expect("typed");

    assert_eq!(
        fixture.terminals.written(),
        vec![(terminal(1), "\u{1b}[200~/review \u{1b}[201~".to_owned())]
    );
}

#[test]
fn control_characters_are_dropped_and_nothing_left_types_nothing() {
    let fixture = fixture();
    let session = fixture.create(None);

    type_text(&fixture, &session.id, "Use the reviewer agent to \r").expect("typed");
    type_text(&fixture, &session.id, "\u{1b}\u{7}").expect("nothing to type");

    assert_eq!(
        fixture.terminals.written(),
        vec![(
            terminal(1),
            "\u{1b}[200~Use the reviewer agent to \n\u{1b}[201~".to_owned()
        )]
    );
}

#[test]
fn a_session_whose_cli_ended_or_that_is_closed_takes_no_text() {
    let fixture = fixture();
    let ended = fixture.create(Some("Ended"));
    fixture.exit(&ended, &terminal(1), 0);
    let closed = fixture.create(Some("Closed"));
    fixture
        .handlers
        .close_session
        .handle(CloseSessionCommand {
            session_id: closed.id.clone(),
        })
        .expect("closed");

    assert_eq!(
        type_text(&fixture, &ended.id, "/x "),
        Err(SessionError::InputRefused {
            session_id: ended.id.clone(),
            blocker: InputBlocker::Exited,
        })
    );
    assert_eq!(
        type_text(&fixture, &closed.id, "/x "),
        Err(SessionError::SessionClosed(closed.id.clone()))
    );
    assert!(matches!(
        type_text(&fixture, "00000000-0000-4000-8000-000000000999", "/x "),
        Err(SessionError::SessionNotFound(_))
    ));
    assert!(fixture.terminals.written().is_empty());
}
