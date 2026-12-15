use std::collections::BTreeMap;

use inbox::{AnswerPendingRequestCommand, InboxError, RequestAnswerView};
use providers::PermissionDecision;
use serde_json::json;

use crate::fakes::{
    SESSION, asked, asked_bash, bash_input, inbox, plan_input, question_input, session, suggestion,
};

fn answer(request_id: &str, answer: RequestAnswerView) -> AnswerPendingRequestCommand {
    AnswerPendingRequestCommand {
        session_id: SESSION.to_owned(),
        request_id: request_id.to_owned(),
        answer,
    }
}

#[test]
fn allowing_sends_the_decision_and_the_request_leaves_the_inbox() {
    let mut inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.changes();

    inbox
        .handlers
        .answer_pending_request
        .handle(answer("r-1", RequestAnswerView::Allow))
        .expect("answered");

    assert_eq!(
        inbox.decisions.sent(),
        [(
            "r-1".to_owned(),
            Some(PermissionDecision::Allow {
                updated_input: None,
                updated_permissions: Vec::new()
            })
        )]
    );
    assert!(inbox.pending_ids().is_empty());
    let changes = inbox.changes();
    assert_eq!(changes.len(), 1);
    assert!(changes[0].requests.is_empty(), "gone in every window");
}

#[test]
fn allow_always_keeps_the_suggested_rule() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    inbox
        .handlers
        .answer_pending_request
        .handle(answer(
            "r-1",
            RequestAnswerView::AllowAlways { suggestion: 0 },
        ))
        .expect("answered");

    assert_eq!(
        inbox.decisions.sent()[0].1,
        Some(PermissionDecision::Allow {
            updated_input: None,
            updated_permissions: vec![suggestion()]
        })
    );
}

#[test]
fn denying_sends_the_message() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    inbox
        .handlers
        .answer_pending_request
        .handle(answer(
            "r-1",
            RequestAnswerView::Deny {
                message: "Use the Makefile".to_owned(),
            },
        ))
        .expect("answered");

    assert_eq!(
        inbox.decisions.sent()[0].1,
        Some(PermissionDecision::Deny {
            message: "Use the Makefile".to_owned(),
            interrupt: false
        })
    );
}

#[test]
fn a_question_is_answered_with_free_text_too() {
    let inbox = inbox();
    inbox.record(asked(
        session(),
        "q-1",
        1_000,
        "AskUserQuestion",
        question_input(),
        None,
    ));
    let answers = BTreeMap::from([(
        "¿Qué color prefieres?".to_owned(),
        "Verde, en realidad".to_owned(),
    )]);

    inbox
        .handlers
        .answer_pending_request
        .handle(answer("q-1", RequestAnswerView::Answers { answers }))
        .expect("answered");

    let mut expected = question_input();
    expected["answers"] = json!({ "¿Qué color prefieres?": "Verde, en realidad" });
    assert_eq!(
        inbox.decisions.sent()[0].1,
        Some(PermissionDecision::Allow {
            updated_input: Some(expected),
            updated_permissions: Vec::new()
        })
    );
}

#[test]
fn a_plan_is_sent_back_from_the_app_but_approved_only_in_its_terminal() {
    let inbox = inbox();
    inbox.record(asked(
        session(),
        "p-1",
        1_000,
        "ExitPlanMode",
        plan_input(),
        None,
    ));

    let approve = inbox
        .handlers
        .answer_pending_request
        .handle(answer("p-1", RequestAnswerView::Allow));

    assert!(matches!(approve, Err(InboxError::AnswerNotSupported(_))));
    assert_eq!(inbox.pending_ids(), ["p-1"], "still pending");
    assert!(inbox.decisions.sent().is_empty());

    inbox
        .handlers
        .answer_pending_request
        .handle(answer(
            "p-1",
            RequestAnswerView::Deny {
                message: "Add a test step".to_owned(),
            },
        ))
        .expect("sent back");
    assert!(inbox.pending_ids().is_empty());
    assert!(matches!(
        &inbox.decisions.sent()[0].1,
        Some(PermissionDecision::Deny { message, .. }) if message == "Add a test step"
    ));
}

#[test]
fn a_request_is_never_answered_twice() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox
        .handlers
        .answer_pending_request
        .handle(answer("r-1", RequestAnswerView::Allow))
        .expect("answered");

    let again = inbox
        .handlers
        .answer_pending_request
        .handle(answer("r-1", RequestAnswerView::Allow));

    assert!(
        matches!(&again, Err(InboxError::RequestNotFound(id)) if id.as_str() == "r-1"),
        "{again:?}"
    );
    assert_eq!(inbox.decisions.sent().len(), 1);
}

#[test]
fn a_request_answered_in_the_terminal_first_is_not_answered_again() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(crate::fakes::ran(1_500, "Bash", bash_input(), None));

    let late = inbox
        .handlers
        .answer_pending_request
        .handle(answer("r-1", RequestAnswerView::Allow));

    assert!(
        matches!(&late, Err(InboxError::RequestNotFound(id)) if id.as_str() == "r-1"),
        "{late:?}"
    );
    assert_eq!(
        inbox.decisions.sent(),
        [("r-1".to_owned(), None)],
        "only released"
    );
}

#[test]
fn a_hook_gone_meanwhile_is_reported_and_the_request_leaves() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.decisions.go_away("r-1");

    let answered = inbox
        .handlers
        .answer_pending_request
        .handle(answer("r-1", RequestAnswerView::Allow));

    assert!(
        matches!(&answered, Err(InboxError::RequestGone { request, .. }) if request.as_str() == "r-1"),
        "{answered:?}"
    );
    assert!(inbox.pending_ids().is_empty());
}

#[test]
fn an_answer_that_does_not_fit_keeps_the_request() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    let wrong = inbox.handlers.answer_pending_request.handle(answer(
        "r-1",
        RequestAnswerView::AllowAlways { suggestion: 7 },
    ));

    assert!(matches!(wrong, Err(InboxError::InvalidAnswer(_))));
    assert_eq!(inbox.pending_ids(), ["r-1"]);
}

#[test]
fn a_bad_session_id_is_refused() {
    let inbox = inbox();

    let refused = inbox
        .handlers
        .answer_pending_request
        .handle(AnswerPendingRequestCommand {
            session_id: "nope".to_owned(),
            request_id: "r-1".to_owned(),
            answer: RequestAnswerView::Allow,
        });

    assert!(
        matches!(&refused, Err(InboxError::InvalidSessionId(raw)) if raw == "nope"),
        "{refused:?}"
    );
}
