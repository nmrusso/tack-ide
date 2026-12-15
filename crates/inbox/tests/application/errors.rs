//! A port that fails keeps its cause: the module error's `source()` chain reaches the I/O error,
//! and the message the command logs (its command error's, the chain rendered by
//! `shared::error_chain`) names it exactly once; the error's own `Display` does not.

use std::error::Error;
use std::io;

use inbox::{AnswerPendingRequestCommand, InboxCommandError, InboxError, RequestAnswerView};
use providers::HookDecisionError;

use crate::fakes::{SESSION, asked_bash, inbox};

/// The first `io::Error` in `error`'s `source()` chain.
fn io_cause<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a io::Error> {
    let mut next = error.source();
    while let Some(cause) = next {
        if let Some(io) = cause.downcast_ref::<io::Error>() {
            return Some(io);
        }
        next = cause.source();
    }
    None
}

fn allow(request_id: &str) -> AnswerPendingRequestCommand {
    AnswerPendingRequestCommand {
        session_id: SESSION.to_owned(),
        request_id: request_id.to_owned(),
        answer: RequestAnswerView::Allow,
    }
}

#[test]
fn an_answer_that_cannot_be_written_to_its_hook_keeps_the_io_error_as_its_cause() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.decisions.break_connection("r-1");

    let error = inbox
        .handlers
        .answer_pending_request
        .handle(allow("r-1"))
        .expect_err("not delivered");

    let InboxError::RequestGone { request, cause } = &error else {
        panic!("not a gone request: {error:?}");
    };
    assert_eq!(request.as_str(), "r-1");
    assert!(
        matches!(cause, Some(HookDecisionError::Undelivered { .. })),
        "{cause:?}"
    );
    assert_eq!(
        io_cause(&error).map(io::Error::kind),
        Some(io::ErrorKind::BrokenPipe)
    );
    assert!(
        !error.to_string().contains("fake broken connection"),
        "{error}"
    );
    let message = InboxCommandError::from(error).message;
    assert_eq!(
        message.matches("fake broken connection").count(),
        1,
        "{message}"
    );
}

#[test]
fn a_hook_already_gone_is_the_cause_of_the_gone_request() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.decisions.go_away("r-1");

    let error = inbox
        .handlers
        .answer_pending_request
        .handle(allow("r-1"))
        .expect_err("gone");

    let cause = error
        .source()
        .and_then(|cause| cause.downcast_ref::<HookDecisionError>());
    assert!(
        matches!(cause, Some(HookDecisionError::Gone(request)) if request.to_string() == "r-1"),
        "{error:?}"
    );
}
