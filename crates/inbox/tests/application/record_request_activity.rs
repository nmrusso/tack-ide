use inbox::{PendingRequestKindView, PendingRequestView, RequestDetailView};
use providers::{ClaudeHook, ClaudeSubagent};
use serde_json::json;

use crate::fakes::{
    SESSION, SUBAGENT, asked, asked_bash, bash_input, failed, hook, hook_closed, inbox, plan_input,
    question_input, ran, session, subagent,
};

fn listed(inbox: &crate::fakes::Inbox) -> Vec<PendingRequestView> {
    inbox
        .handlers
        .list_pending_requests
        .handle(inbox::ListPendingRequestsQuery {})
}

#[test]
fn a_waiting_permission_request_reaches_the_inbox_with_what_it_asks() {
    let mut inbox = inbox();

    inbox.record(asked_bash("r-1", 1_000));

    let [request] = listed(&inbox).try_into().expect("one request");
    assert_eq!(request.id, "r-1");
    assert_eq!(request.session_id, SESSION);
    assert_eq!(request.kind, PendingRequestKindView::Permission);
    assert_eq!(request.agent_id, None);
    assert_eq!(request.tool_name.as_deref(), Some("Bash"));
    assert_eq!(request.summary, "python3 -c 'print(6*7)'");
    assert_eq!(
        request.detail,
        RequestDetailView::Command {
            command: "python3 -c 'print(6*7)'".to_owned(),
            description: Some("Run python3 print(6*7)".to_owned()),
            sandbox_disabled: false,
            run_in_background: false,
        }
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&request.tool_input_json).expect("JSON"),
        bash_input()
    );
    let [suggestion] = request.suggestions.try_into().expect("one suggestion");
    assert_eq!(suggestion.kind, "addRules");
    assert_eq!(suggestion.destination.as_deref(), Some("localSettings"));
    assert_eq!(suggestion.rules[0].tool_name, "Bash");
    assert_eq!(
        suggestion.rules[0].rule_content.as_deref(),
        Some("python3 -c 'print(6*7)'")
    );
    assert_eq!(request.cwd.as_deref(), Some("/tmp/spike/repo"));
    assert_eq!(request.received_at, 1_000.0);
    let changes = inbox.changes();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].session_id, session());
    assert_eq!(changes[0].requests.len(), 1);
}

#[test]
fn a_request_whose_hook_does_not_wait_is_left_to_the_terminal() {
    let mut inbox = inbox();
    let mut activity = asked_bash("r-1", 1_000);
    if let providers::ProviderActivity::Claude(event) = &mut activity.activity
        && let ClaudeHook::PermissionRequest(request) = &mut event.hook
    {
        request.awaiting = None;
    }

    inbox.record(activity);

    assert!(inbox.pending_ids().is_empty());
    assert!(inbox.changes().is_empty());
}

#[test]
fn a_subagents_request_names_it_and_what_it_was_asked_to_do() {
    let inbox = inbox();

    inbox.record(asked(
        session(),
        "r-1",
        1_000,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));

    let request = &listed(&inbox)[0];
    assert_eq!(request.agent_id.as_deref(), Some(SUBAGENT));
    assert_eq!(request.agent_type.as_deref(), Some("general-purpose"));
    assert_eq!(
        request.agent_description.as_deref(),
        Some("Run the one-liner")
    );
}

#[test]
fn questions_and_plans_come_typed() {
    let inbox = inbox();

    inbox.record(asked(
        session(),
        "q-1",
        1_000,
        "AskUserQuestion",
        question_input(),
        None,
    ));
    inbox.record(asked(
        session(),
        "p-1",
        1_001,
        "ExitPlanMode",
        plan_input(),
        None,
    ));

    let [question, plan] = listed(&inbox).try_into().expect("two requests");
    assert_eq!(question.kind, PendingRequestKindView::Question);
    let RequestDetailView::Questions { questions } = question.detail else {
        panic!("not questions");
    };
    assert_eq!(questions[0].question, "¿Qué color prefieres?");
    assert_eq!(questions[0].header.as_deref(), Some("Color"));
    assert!(!questions[0].multi_select);
    assert_eq!(questions[0].options[1].label, "Azul");
    assert_eq!(
        questions[0].options[1].description.as_deref(),
        Some("Elegir azul")
    );
    assert!(question.suggestions.is_empty());
    assert_eq!(plan.kind, PendingRequestKindView::Plan);
    assert_eq!(
        plan.detail,
        RequestDetailView::Plan {
            plan: "# Plan\n\nCreate `hello.txt`.".to_owned(),
            plan_file_path: Some("/home/user/.claude/plans/p.md".to_owned()),
        }
    );
}

#[test]
fn file_and_web_tools_come_typed_and_others_as_json() {
    let inbox = inbox();
    let edit = json!({ "file_path": "/r/a.rs", "old_string": "a", "new_string": "b" });
    let write = json!({ "file_path": "/r/b.rs", "content": "fn main() {}" });
    let fetch = json!({ "url": "https://example.com", "prompt": "Summarize" });
    let mcp = json!({ "title": "Bug" });

    for (n, (tool, input)) in [
        ("Edit", edit),
        ("Write", write),
        ("WebFetch", fetch),
        ("mcp__github__create_issue", mcp),
    ]
    .into_iter()
    .enumerate()
    {
        inbox.record(asked(
            session(),
            &format!("r-{n}"),
            1_000 + i64::try_from(n).expect("a few requests"),
            tool,
            input,
            None,
        ));
    }

    let details: Vec<RequestDetailView> = listed(&inbox)
        .into_iter()
        .map(|request| request.detail)
        .collect();
    assert_eq!(
        details,
        [
            RequestDetailView::FileEdit {
                file_path: "/r/a.rs".to_owned(),
                old_string: "a".to_owned(),
                new_string: "b".to_owned(),
                replace_all: false,
            },
            RequestDetailView::FileWrite {
                file_path: "/r/b.rs".to_owned(),
                content: "fn main() {}".to_owned(),
            },
            RequestDetailView::WebFetch {
                url: "https://example.com".to_owned(),
                prompt: Some("Summarize".to_owned()),
            },
            RequestDetailView::Other,
        ]
    );
}

#[test]
fn the_same_request_twice_is_one_item() {
    let mut inbox = inbox();

    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(asked_bash("r-1", 1_000));

    assert_eq!(inbox.pending_ids(), ["r-1"]);
    assert_eq!(inbox.changes().len(), 1);
    assert!(
        inbox.decisions.sent().is_empty(),
        "the waiting hook is kept"
    );
}

#[test]
fn answered_in_the_terminal_it_leaves_the_inbox_and_its_hook_is_released() {
    let mut inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    inbox.record(ran(1_500, "Bash", bash_input(), None));

    assert!(inbox.pending_ids().is_empty());
    assert_eq!(inbox.changes().last().map(|c| c.requests.len()), Some(0));
    assert_eq!(inbox.decisions.sent(), [("r-1".to_owned(), None)]);
}

#[test]
fn a_call_that_failed_also_answered_it() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    inbox.record(failed(1_500, "Bash", bash_input()));

    assert!(inbox.pending_ids().is_empty());
}

#[test]
fn a_question_answered_in_the_terminal_leaves_with_its_answers() {
    let inbox = inbox();
    inbox.record(asked(
        session(),
        "q-1",
        1_000,
        "AskUserQuestion",
        question_input(),
        None,
    ));
    let mut answered = question_input();
    answered["answers"] = json!({ "¿Qué color prefieres?": "Azul" });

    inbox.record(ran(1_500, "AskUserQuestion", answered, None));

    assert!(inbox.pending_ids().is_empty());
}

#[test]
fn another_call_or_another_agents_call_leaves_it_pending() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));

    inbox.record(ran(1_500, "Bash", json!({ "command": "ls" }), None));
    inbox.record(ran(1_600, "Bash", bash_input(), Some(subagent())));

    assert_eq!(inbox.pending_ids(), ["r-1"]);
    assert!(inbox.decisions.sent().is_empty());
}

#[test]
fn a_request_reaching_the_app_after_its_call_finished_is_released_at_once() {
    let mut inbox = inbox();
    inbox.record(ran(1_500, "Bash", bash_input(), None));

    inbox.record(asked_bash("r-1", 1_000));

    assert!(inbox.pending_ids().is_empty());
    assert!(inbox.changes().is_empty(), "it never showed");
    assert_eq!(inbox.decisions.sent(), [("r-1".to_owned(), None)]);
}

#[test]
fn a_hook_that_ended_takes_its_request_away_without_a_release() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(asked_bash("r-2", 1_001));

    inbox.record(hook_closed("r-1"));

    assert_eq!(inbox.pending_ids(), ["r-2"]);
    assert!(inbox.decisions.sent().is_empty());
}

#[test]
fn the_main_turn_ending_settles_only_the_main_agents_requests() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(asked(
        session(),
        "r-2",
        1_001,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));

    // Seen in a real run: a background subagent's request outlives the main agent's `Stop`.
    inbox.record(hook(
        1_100,
        ClaudeHook::Stop {
            last_assistant_message: None,
        },
    ));

    assert_eq!(inbox.pending_ids(), ["r-2"]);
    assert_eq!(inbox.decisions.sent(), [("r-1".to_owned(), None)]);
}

#[test]
fn a_subagent_stopping_settles_its_requests() {
    let inbox = inbox();
    inbox.record(asked(
        session(),
        "r-1",
        1_000,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));
    inbox.record(asked_bash("r-2", 1_001));

    inbox.record(hook(
        1_100,
        ClaudeHook::SubagentStop {
            subagent: ClaudeSubagent {
                agent_id: SUBAGENT.to_owned(),
                agent_type: None,
            },
            last_assistant_message: None,
            agent_transcript_path: None,
        },
    ));

    assert_eq!(inbox.pending_ids(), ["r-2"]);
}

#[test]
fn the_session_ending_settles_everything_but_a_clear_does_not() {
    let inbox = inbox();
    inbox.record(asked_bash("r-1", 1_000));
    inbox.record(asked(
        session(),
        "r-2",
        1_001,
        "Bash",
        bash_input(),
        Some(subagent()),
    ));

    inbox.record(hook(
        1_100,
        ClaudeHook::SessionEnd {
            reason: Some("clear".to_owned()),
        },
    ));
    assert_eq!(inbox.pending_ids().len(), 2);

    inbox.record(hook(
        1_200,
        ClaudeHook::SessionEnd {
            reason: Some("prompt_input_exit".to_owned()),
        },
    ));
    assert!(inbox.pending_ids().is_empty());
}
