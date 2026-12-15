use std::collections::BTreeMap;

use serde_json::json;

use super::*;

fn session() -> SessionId {
    SessionId::parse("0190aaaa-0000-7000-8000-000000000001").expect("id")
}

fn stamp(millis: i64) -> HookStamp {
    HookStamp {
        fired_at: Timestamp::from_millis(millis),
        seq: 0,
    }
}

fn hook_id(text: &str) -> HookRequestId {
    HookRequestId::parse(text).expect("id")
}

fn request(tool_name: &str, tool_input: Value, agent: Option<&str>) -> PendingRequest {
    PendingRequest::from_hook(HookRequest {
        session_id: session(),
        hook: hook_id("r-1"),
        agent: agent.map(|agent_id| RequestingAgent {
            agent_id: agent_id.to_owned(),
            agent_type: Some("general-purpose".to_owned()),
            description: None,
        }),
        tool_name: tool_name.to_owned(),
        tool_input,
        suggestions: vec![json!({ "type": "addRules", "rules": [] })],
        cwd: None,
        received_at: Timestamp::from_millis(1_000),
        fired: Some(stamp(1_000)),
    })
}

fn bash() -> PendingRequest {
    request(
        "Bash",
        json!({ "command": "ls", "description": "List" }),
        None,
    )
}

fn question() -> PendingRequest {
    request(
        "AskUserQuestion",
        json!({ "questions": [
            { "question": "Color?", "options": [{ "label": "Red" }, { "label": "Blue" }] },
            { "question": "Size?", "options": [{ "label": "S" }] }
        ] }),
        None,
    )
}

fn plan() -> PendingRequest {
    request("ExitPlanMode", json!({ "plan": "# Plan" }), None)
}

fn finished(tool_name: &str, tool_input: Value, agent: Option<&str>) -> FinishedToolCall {
    FinishedToolCall {
        agent_id: agent.map(str::to_owned),
        tool_name: tool_name.to_owned(),
        tool_input,
        fired: Some(stamp(2_000)),
    }
}

fn answers(pairs: &[(&str, &str)]) -> RequestAnswer {
    RequestAnswer::Answers(
        pairs
            .iter()
            .map(|(q, a)| ((*q).to_owned(), (*a).to_owned()))
            .collect::<BTreeMap<_, _>>(),
    )
}

#[test]
fn its_kind_follows_the_tool() {
    assert_eq!(bash().kind(), RequestKind::Permission);
    assert_eq!(question().kind(), RequestKind::Question);
    assert_eq!(plan().kind(), RequestKind::Plan);
    assert_eq!(bash().id().as_str(), "r-1");
}

#[test]
fn a_permission_is_allowed_once_or_always_with_a_suggestion_or_denied() {
    let bash = bash();

    assert_eq!(
        bash.decide(&RequestAnswer::Allow).ok(),
        Some(PermissionDecision::Allow {
            updated_input: None,
            updated_permissions: Vec::new()
        })
    );
    assert_eq!(
        bash.decide(&RequestAnswer::AllowAlways { suggestion: 0 })
            .ok(),
        Some(PermissionDecision::Allow {
            updated_input: None,
            updated_permissions: vec![json!({ "type": "addRules", "rules": [] })]
        })
    );
    assert_eq!(
        bash.decide(&RequestAnswer::Deny {
            message: " not on main ".to_owned()
        })
        .ok(),
        Some(PermissionDecision::Deny {
            message: "not on main".to_owned(),
            interrupt: false
        })
    );
}

#[test]
fn a_deny_without_a_reason_says_the_user_denied_it() {
    assert_eq!(
        bash()
            .decide(&RequestAnswer::Deny {
                message: "  ".to_owned()
            })
            .ok(),
        Some(PermissionDecision::Deny {
            message: PendingRequest::DENIED.to_owned(),
            interrupt: false
        })
    );
}

#[test]
fn an_unknown_suggestion_or_answers_do_not_fit_a_permission() {
    assert!(matches!(
        bash().decide(&RequestAnswer::AllowAlways { suggestion: 1 }),
        Err(InboxError::InvalidAnswer(_))
    ));
    assert!(matches!(
        bash().decide(&answers(&[("Color?", "Red")])),
        Err(InboxError::AnswerNotSupported(_))
    ));
}

#[test]
fn a_question_is_answered_with_its_input_and_the_answers() {
    assert_eq!(
        question()
            .decide(&answers(&[("Color?", "Blue"), ("Size?", "my own size")]))
            .ok(),
        Some(PermissionDecision::Allow {
            updated_input: Some(json!({
                "questions": question().tool_input()["questions"],
                "answers": { "Color?": "Blue", "Size?": "my own size" }
            })),
            updated_permissions: Vec::new()
        })
    );
}

#[test]
fn a_question_needs_answers_to_what_it_asked() {
    for wrong in [
        answers(&[]),
        answers(&[("Weight?", "1")]),
        answers(&[("Color?", " ")]),
    ] {
        assert!(
            matches!(question().decide(&wrong), Err(InboxError::InvalidAnswer(_))),
            "{wrong:?}"
        );
    }
    assert!(matches!(
        question().decide(&RequestAnswer::Allow),
        Err(InboxError::AnswerNotSupported(_))
    ));
    assert!(matches!(
        question()
            .decide(&RequestAnswer::Deny {
                message: String::new()
            })
            .ok(),
        Some(PermissionDecision::Deny { .. })
    ));
}

#[test]
fn a_plan_can_only_be_sent_back_from_the_app() {
    assert_eq!(
        plan()
            .decide(&RequestAnswer::Deny {
                message: "Add tests".to_owned()
            })
            .ok(),
        Some(PermissionDecision::Deny {
            message: "Add tests".to_owned(),
            interrupt: false
        })
    );
    assert_eq!(
        plan()
            .decide(&RequestAnswer::Deny {
                message: String::new()
            })
            .ok(),
        Some(PermissionDecision::Deny {
            message: PendingRequest::KEEP_PLANNING.to_owned(),
            interrupt: false
        })
    );
    assert!(matches!(
        plan().decide(&RequestAnswer::Allow),
        Err(InboxError::AnswerNotSupported(_))
    ));
}

#[test]
fn a_waiting_session_takes_no_answer() {
    let open = PendingRequest::open_session(session(), Timestamp::from_millis(5));

    assert_eq!(open.kind(), RequestKind::OpenSession);
    assert_eq!(open.hook(), None);
    assert!(matches!(
        open.decide(&RequestAnswer::Allow),
        Err(InboxError::AnswerNotSupported(_))
    ));
}

#[test]
fn the_call_it_asked_for_finishing_settles_it() {
    let bash = bash();

    assert!(bash.is_settled_by(&RequestSignal::ToolFinished(finished(
        "Bash",
        json!({ "command": "ls", "description": "List" }),
        None
    ))));
    assert!(!bash.is_settled_by(&RequestSignal::ToolFinished(finished(
        "Bash",
        json!({ "command": "pwd" }),
        None
    ))));
    assert!(!bash.is_settled_by(&RequestSignal::ToolFinished(finished(
        "Bash",
        json!({ "command": "ls", "description": "List" }),
        Some("a1")
    ))));
}

#[test]
fn a_question_finishes_with_its_answers_added() {
    let mut input = question().tool_input().clone();
    input["answers"] = json!({ "Color?": "Red" });

    assert!(
        question().is_settled_by(&RequestSignal::ToolFinished(finished(
            "AskUserQuestion",
            input,
            None
        )))
    );
}

#[test]
fn the_main_agents_turn_ending_settles_only_its_requests() {
    let subagents = request("Bash", json!({ "command": "ls" }), Some("a1"));

    assert!(bash().is_settled_by(&RequestSignal::TurnEnded));
    assert!(!subagents.is_settled_by(&RequestSignal::TurnEnded));
    assert!(subagents.is_settled_by(&RequestSignal::SubagentStopped {
        agent_id: "a1".to_owned()
    }));
    assert!(!subagents.is_settled_by(&RequestSignal::SubagentStopped {
        agent_id: "a2".to_owned()
    }));
    assert!(!bash().is_settled_by(&RequestSignal::SubagentStopped {
        agent_id: "a1".to_owned()
    }));
}

#[test]
fn the_session_ending_settles_everything_and_waiting_ends_only_open_session_items() {
    let open = PendingRequest::open_session(session(), Timestamp::from_millis(5));

    assert!(bash().is_settled_by(&RequestSignal::SessionEnded));
    assert!(open.is_settled_by(&RequestSignal::SessionEnded));
    assert!(open.is_settled_by(&RequestSignal::StoppedWaiting));
    assert!(!bash().is_settled_by(&RequestSignal::StoppedWaiting));
    assert!(!open.is_settled_by(&RequestSignal::TurnEnded));
}
