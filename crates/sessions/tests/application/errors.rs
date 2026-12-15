use std::error::Error;
use std::io;

use sessions::{
    SendToSessionCommand, SessionCommandError, SessionError, SessionErrorKind, SessionId,
};
use shared::FailureCause;

use crate::fakes::{Fixture, fixture};

/// Every error of `error`'s cause chain, outermost first (itself excluded).
fn causes<'a>(error: &'a (dyn Error + 'static)) -> Vec<&'a (dyn Error + 'static)> {
    let mut causes = Vec::new();
    let mut next = error.source();
    while let Some(cause) = next {
        causes.push(cause);
        next = cause.source();
    }
    causes
}

/// The I/O error `error`'s chain carries, when one of its causes holds it.
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    causes(error)
        .into_iter()
        .filter_map(|cause| cause.downcast_ref::<FailureCause>())
        .find_map(FailureCause::downcast_ref::<io::Error>)
}

/// Sends `hi` to a session whose terminal write fails with `failure`.
fn send_failing_with(fixture: &Fixture, failure: io::Error) -> SessionError {
    let session = fixture.create(None);
    *fixture.terminals.fail_next_write.lock().expect("lock") =
        Some(SessionError::InputFailed(FailureCause::new(failure)));
    fixture
        .handlers
        .send_to_session
        .handle(SendToSessionCommand {
            session_id: SessionId::parse(&session.id).expect("session id"),
            text: "hi".to_owned(),
            submit: false,
        })
        .expect_err("the write failed")
}

#[test]
fn a_failed_terminal_write_keeps_its_io_error_in_the_cause_chain() {
    let fixture = fixture();

    let failed = send_failing_with(
        &fixture,
        io::Error::new(io::ErrorKind::BrokenPipe, "pty gone"),
    );

    let cause = io_cause(&failed).expect("the I/O error is in the chain");
    assert_eq!(cause.kind(), io::ErrorKind::BrokenPipe);
    assert_eq!(cause.to_string(), "pty gone");
}

#[test]
fn the_command_failure_tells_the_cause() {
    let fixture = fixture();
    let failed = send_failing_with(&fixture, io::Error::other("pty gone"));

    let reported = SessionCommandError::from(failed);

    assert_eq!(reported.kind, SessionErrorKind::Terminal);
    assert!(
        reported.message.contains("pty gone"),
        "{}",
        reported.message
    );
}

#[test]
fn not_found_names_the_session_by_its_id() {
    let fixture = fixture();
    let unknown = SessionId::new();

    let result = fixture
        .handlers
        .send_to_session
        .handle(SendToSessionCommand {
            session_id: unknown,
            text: "hi".to_owned(),
            submit: false,
        });

    assert_eq!(result, Err(SessionError::SessionNotFound(unknown)));
}
