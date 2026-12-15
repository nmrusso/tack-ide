//! A change that leaves a session's pending requests as they were publishes nothing.

use inbox::{
    AnswerPendingRequestCommand, ForgetSessionRequestsCommand, InboxError, RequestAnswerView,
    TrackSessionWaitingCommand,
};
use serde_json::json;

use crate::fakes::{SESSION, asked_bash, hook_closed, inbox, other_session, ran, session};

#[test]
fn a_call_that_settles_nothing_publishes_nothing() {
    let mut inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.changes();

    inbox.record(ran(1_500, "Bash", json!({ "command": "ls" }), None));
    inbox.record(hook_closed("r-9"));

    assert_eq!(inbox.pending_ids(), ["r-1"]);
    assert!(inbox.changes().is_empty());
}

#[test]
fn an_answer_that_does_not_fit_publishes_nothing() {
    let mut inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.changes();

    let wrong = inbox
        .handlers
        .answer_pending_request
        .handle(AnswerPendingRequestCommand {
            session_id: SESSION.to_owned(),
            request_id: "r-1".to_owned(),
            answer: RequestAnswerView::AllowAlways { suggestion: 7 },
        });

    assert!(matches!(wrong, Err(InboxError::InvalidAnswer(_))));
    assert!(inbox.changes().is_empty());
}

#[test]
fn forgetting_or_stopping_a_session_without_requests_publishes_nothing() {
    let mut inbox = inbox();

    inbox
        .handlers
        .forget_session_requests
        .handle(ForgetSessionRequestsCommand {
            session_id: session(),
        });
    inbox
        .handlers
        .track_session_waiting
        .handle(TrackSessionWaitingCommand {
            session_id: other_session(),
            waiting: false,
        });

    assert!(inbox.changes().is_empty());
    assert!(inbox.decisions.sent().is_empty());
}
