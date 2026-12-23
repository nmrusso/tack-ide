//! Which subagents wait for the user, as the inbox tells it: from their request until it is
//! settled, whatever settles it.

use inbox::{
    AnswerPendingRequestCommand, ForgetSessionRequestsCommand, ListPendingRequestsQuery,
    PendingRequestKindView, RequestAnswerView,
};
use providers::{ClaudeHook, HookWaitEnd};

use crate::fakes::{
    Inbox, SESSION, SUBAGENT, asked, asked_bash, bash_input, hook, hook_closed, hook_ended, inbox,
    ran, session, started, subagent,
};

/// `inbox` with the subagent's request `r-1` pending.
fn waiting_inbox() -> Inbox {
    let inbox = inbox();
    inbox.record(asked(
        session(),
        "r-1",
        1_000,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));
    assert_eq!(inbox.waiting(), Some(vec![(SUBAGENT.to_owned(), 1_000)]));
    inbox
}

#[test]
fn answering_ends_the_wait() {
    let inbox = waiting_inbox();

    inbox
        .handlers
        .answer_pending_request
        .handle(AnswerPendingRequestCommand {
            session_id: SESSION.to_owned(),
            request_id: "r-1".to_owned(),
            answer: RequestAnswerView::Allow,
        })
        .expect("answered");

    assert_eq!(inbox.waiting(), Some(Vec::new()));
}

#[test]
fn its_tool_finishing_its_hook_ending_or_its_own_end_ends_the_wait() {
    let settled = [
        ran(1_500, "Bash", bash_input(), Some(subagent())),
        hook_closed("r-1"),
        hook(
            1_500,
            ClaudeHook::SubagentStop {
                subagent: subagent(),
                last_assistant_message: None,
                agent_transcript_path: None,
            },
        ),
        hook(1_500, ClaudeHook::SessionEnd { reason: None }),
    ];
    for activity in settled {
        let inbox = waiting_inbox();
        inbox.record(activity.clone());
        assert_eq!(inbox.waiting(), Some(Vec::new()), "{activity:?}");
    }
}

#[test]
fn the_main_agents_turn_ending_does_not_end_it_but_closing_the_session_does() {
    let inbox = waiting_inbox();

    inbox.record(hook(
        1_500,
        ClaudeHook::Stop {
            last_assistant_message: None,
        },
    ));
    assert_eq!(inbox.waiting(), Some(vec![(SUBAGENT.to_owned(), 1_000)]));

    inbox
        .handlers
        .forget_session_requests
        .handle(ForgetSessionRequestsCommand {
            session_id: session(),
        });
    assert_eq!(inbox.waiting(), Some(Vec::new()));
}

#[test]
fn the_main_agents_request_makes_no_subagent_wait() {
    let inbox = inbox();

    inbox.record(asked_bash("r-1", 1_000));

    assert_eq!(inbox.waiting(), Some(Vec::new()));
}

#[test]
fn a_request_waited_for_in_full_keeps_it_waiting_until_it_goes_on_in_the_terminal() {
    let inbox = waiting_inbox();

    inbox.record(hook_ended("r-1", HookWaitEnd::RanOut, 2_000));

    assert_eq!(inbox.waiting(), Some(vec![(SUBAGENT.to_owned(), 1_000)]));
    let listed = inbox
        .handlers
        .list_pending_requests
        .handle(ListPendingRequestsQuery {});
    assert_eq!(listed[0].kind, PendingRequestKindView::OpenSession);
    assert_eq!(listed[0].tool_name.as_deref(), Some("Bash"));
    assert!(
        inbox.decisions.sent().is_empty(),
        "its hook is gone: nothing to release"
    );

    inbox.record(started(2_500, "Read", Some(subagent())));
    assert_eq!(inbox.waiting(), Some(Vec::new()));
}

/// The app's clock says nothing of it: a computer suspended for hours moves it, not the wait.
#[test]
fn a_hook_killed_long_after_its_request_still_ends_the_wait() {
    let inbox = waiting_inbox();

    inbox.record(hook_ended("r-1", HookWaitEnd::Cut, i64::MAX / 2));

    assert_eq!(inbox.waiting(), Some(Vec::new()));
}
