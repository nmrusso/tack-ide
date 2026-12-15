use inbox::{PendingRequestKindView, RequestAnswerView, TrackSessionWaitingCommand};
use shared::{SessionId, Timestamp};

use crate::fakes::{OTHER_SESSION, inbox, other_session, session};

fn waiting(session_id: SessionId, waiting: bool) -> TrackSessionWaitingCommand {
    TrackSessionWaitingCommand {
        session_id,
        waiting,
    }
}

#[test]
fn a_waiting_codex_session_is_listed_to_be_opened_once() {
    let mut inbox = inbox();
    inbox.clock.set(Timestamp::from_millis(5_000));

    for _ in 0..2 {
        inbox
            .handlers
            .track_session_waiting
            .handle(waiting(other_session(), true));
    }

    let requests = inbox
        .handlers
        .list_pending_requests
        .handle(inbox::ListPendingRequestsQuery {});
    let [request] = requests.try_into().expect("one item");
    assert_eq!(request.kind, PendingRequestKindView::OpenSession);
    assert_eq!(request.session_id, OTHER_SESSION);
    assert_eq!(request.id, format!("open-session-{OTHER_SESSION}"));
    assert_eq!(request.tool_name, None);
    assert_eq!(request.received_at, 5_000.0);
    assert_eq!(inbox.changes().len(), 1);
}

#[test]
fn it_cannot_be_answered_from_the_app_and_leaves_when_the_session_stops_waiting() {
    let inbox = inbox();
    inbox
        .handlers
        .track_session_waiting
        .handle(waiting(other_session(), true));

    let answered =
        inbox
            .handlers
            .answer_pending_request
            .handle(inbox::AnswerPendingRequestCommand {
                session_id: OTHER_SESSION.to_owned(),
                request_id: format!("open-session-{OTHER_SESSION}"),
                answer: RequestAnswerView::Allow,
            });
    assert!(matches!(
        answered,
        Err(inbox::InboxError::AnswerNotSupported(_))
    ));

    inbox
        .handlers
        .track_session_waiting
        .handle(waiting(other_session(), false));
    assert!(inbox.pending_ids().is_empty());
}

#[test]
fn a_waiting_claude_session_adds_nothing() {
    let mut inbox = inbox();

    inbox
        .handlers
        .track_session_waiting
        .handle(waiting(session(), true));

    assert!(inbox.pending_ids().is_empty());
    assert!(inbox.changes().is_empty());
}

#[test]
fn a_claude_session_that_stops_waiting_keeps_its_hook_requests() {
    let inbox = inbox();
    inbox.record(crate::fakes::asked_bash("r-1", 1_000));

    inbox
        .handlers
        .track_session_waiting
        .handle(waiting(session(), false));

    assert_eq!(inbox.pending_ids(), ["r-1"]);
}
