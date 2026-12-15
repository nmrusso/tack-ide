use sessions::{
    InputBlocker, InputDelivery, SendToSessionCommand, SessionActivity, SessionError, SessionId,
    WaitReason,
};

use crate::fakes::{fixture, terminal};

fn send(id: &str, text: &str, submit: bool) -> SendToSessionCommand {
    SendToSessionCommand {
        session_id: SessionId::parse(id).expect("session id"),
        text: text.to_owned(),
        submit,
    }
}

#[test]
fn a_message_is_pasted_whole_into_the_sessions_terminal_then_submitted() {
    let fixture = fixture();
    let session = fixture.create(None);

    let delivery =
        fixture
            .handlers
            .send_to_session
            .handle(send(&session.id, "Fix this:\nline 2", true));

    assert_eq!(delivery, Ok(InputDelivery::Delivered));
    assert_eq!(
        fixture.terminals.written(),
        vec![
            (
                terminal(1),
                "\u{1b}[200~Fix this:\nline 2\u{1b}[201~".to_owned()
            ),
            (terminal(1), "\r".to_owned()),
        ]
    );
}

#[test]
fn without_submit_the_message_is_only_pasted() {
    let fixture = fixture();
    let session = fixture.create(None);

    fixture
        .handlers
        .send_to_session
        .handle(send(&session.id, "draft", false))
        .expect("sent");

    assert_eq!(
        fixture.terminals.written(),
        vec![(terminal(1), "\u{1b}[200~draft\u{1b}[201~".to_owned())]
    );
}

#[test]
fn a_message_with_nothing_left_once_cleaned_writes_nothing_not_even_the_enter() {
    let fixture = fixture();
    let session = fixture.create(None);

    let delivery = fixture
        .handlers
        .send_to_session
        .handle(send(&session.id, "\u{1b}\u{7}", true));

    assert_eq!(delivery, Ok(InputDelivery::Delivered));
    assert!(fixture.terminals.written().is_empty());
}

#[test]
fn a_working_agent_gets_it_queued() {
    let fixture = fixture();
    let session = fixture.create(None);
    fixture.report(&session, SessionActivity::Working);

    let delivery = fixture
        .handlers
        .send_to_session
        .handle(send(&session.id, "next", true));

    assert_eq!(delivery, Ok(InputDelivery::Queued));
    assert_eq!(fixture.terminals.written().len(), 2);
}

#[test]
fn an_exited_session_or_one_waiting_for_an_answer_refuses_it_and_nothing_is_written() {
    let fixture = fixture();
    let exited = fixture.create(None);
    fixture.exit(&exited, &terminal(1), 0);
    let waiting = fixture.create(None);
    fixture.report(&waiting, SessionActivity::Waiting(WaitReason::Permission));

    let refused_exited = fixture
        .handlers
        .send_to_session
        .handle(send(&exited.id, "hi", true));
    let refused_waiting = fixture
        .handlers
        .send_to_session
        .handle(send(&waiting.id, "hi", true));

    assert_eq!(
        refused_exited,
        Err(SessionError::InputRefused {
            session_id: exited.id,
            blocker: InputBlocker::Exited,
        })
    );
    assert_eq!(
        refused_waiting,
        Err(SessionError::InputRefused {
            session_id: waiting.id,
            blocker: InputBlocker::AwaitingAnswer,
        })
    );
    assert!(fixture.terminals.written().is_empty());
}

#[test]
fn an_unknown_session_is_not_found_and_a_failed_write_is_reported() {
    let fixture = fixture();
    let unknown = SessionId::new();
    let session = fixture.create(None);
    *fixture.terminals.fail_next_write.lock().expect("lock") = Some(SessionError::InputFailed(
        shared::FailureCause::new(std::io::Error::other("pty gone")),
    ));

    let not_found = fixture
        .handlers
        .send_to_session
        .handle(SendToSessionCommand {
            session_id: unknown,
            text: "hi".to_owned(),
            submit: true,
        });
    let failed = fixture
        .handlers
        .send_to_session
        .handle(send(&session.id, "hi", true));

    assert_eq!(not_found, Err(SessionError::SessionNotFound(unknown)));
    assert_eq!(
        failed,
        Err(SessionError::InputFailed(shared::FailureCause::new(
            std::io::Error::other("pty gone")
        )))
    );
}
