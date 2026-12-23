//! Contract: the hook payloads `claude 2.1.346` really sends (recorded from real runs, see
//! `tests/fixtures/claude-2.1.346/README.md`) decode into the typed `ClaudeHook`s. Unknown fields are
//! ignored; a field of an unexpected type is treated as missing.

use std::path::PathBuf;

use providers::{
    ClaudeAgentAnswer, ClaudeHook, ClaudeHookEvent, ClaudePermissionRequest, ClaudeSubagent,
    ProviderActivity,
};
use serde_json::{Value, json};

use crate::hook_support::{envelope, fixture, listening, next_event, send};

const CLAUDE_SESSION: &str = "3f1c2a4e-5b6d-4e7f-8a9b-0c1d2e3f4a5b";
const SUBAGENT_ID: &str = "a4a24bec287c0acb5";

fn decode(payload: Value) -> ClaudeHookEvent {
    let mut on = listening();
    send(on.listener.socket_path(), &envelope(payload));
    let ProviderActivity::Claude(claude) = next_event(&mut on.events).activity else {
        panic!("not a Claude activity");
    };
    claude
}

fn subagent() -> ClaudeSubagent {
    ClaudeSubagent {
        agent_id: SUBAGENT_ID.to_owned(),
        agent_type: Some("general-purpose".to_owned()),
    }
}

#[test]
fn every_payload_carries_the_claude_session_its_transcript_and_cwd() {
    let event = decode(fixture("stop"));

    assert_eq!(event.claude_session_id.as_deref(), Some(CLAUDE_SESSION));
    assert_eq!(
        event.transcript_path,
        Some(PathBuf::from(format!(
            "/home/user/.claude/projects/-tmp-spike-repo/{CLAUDE_SESSION}.jsonl"
        )))
    );
    assert_eq!(event.cwd, Some(PathBuf::from("/tmp/spike/repo")));
}

#[test]
fn session_start() {
    assert_eq!(
        decode(fixture("session_start")).hook,
        ClaudeHook::SessionStart {
            source: Some("startup".to_owned())
        }
    );
    assert_eq!(
        decode(fixture("session_start_interactive")).hook,
        ClaudeHook::SessionStart {
            source: Some("startup".to_owned())
        }
    );
}

#[test]
fn user_prompt_submit() {
    assert_eq!(
        decode(fixture("user_prompt_submit")).hook,
        ClaudeHook::UserPromptSubmit
    );
}

#[test]
fn pre_tool_use_of_the_agent_tool_launches_a_subagent() {
    let ClaudeHook::PreToolUse(tool) = decode(fixture("pre_tool_use_agent")).hook else {
        panic!("not PreToolUse");
    };

    assert_eq!(tool.tool_name, "Agent");
    assert_eq!(
        tool.tool_use_id.as_deref(),
        Some("toolu_01HPx99T3zBW41vC9tEegXvH")
    );
    assert_eq!(tool.tool_input["subagent_type"], "general-purpose");
    assert_eq!(tool.tool_input["description"], "Contar archivos .txt");
    assert!(tool.launches_subagent());
    assert!(!tool.is_in_subagent());
}

#[test]
fn subagent_start() {
    assert_eq!(
        decode(fixture("subagent_start")).hook,
        ClaudeHook::SubagentStart(subagent())
    );
}

#[test]
fn tools_inside_a_subagent_name_it() {
    let ClaudeHook::PreToolUse(pre) = decode(fixture("pre_tool_use_in_subagent")).hook else {
        panic!("not PreToolUse");
    };
    assert_eq!(pre.tool_name, "Bash");
    assert_eq!(pre.subagent, Some(subagent()));
    assert!(pre.tool_input["command"].is_string());

    let post = decode(fixture("post_tool_use_in_subagent")).hook;
    let ClaudeHook::PostToolUse {
        tool, duration_ms, ..
    } = post
    else {
        panic!("not PostToolUse");
    };
    assert_eq!(
        tool.tool_use_id.as_deref(),
        Some("toolu_01K6LdzbpLbq2ziFBYLcrvVK")
    );
    assert_eq!(tool.subagent, Some(subagent()));
    assert_eq!(duration_ms, Some(39));
}

#[test]
fn a_tool_call_carries_the_paths_it_works_on_resolved_against_the_hooks_cwd() {
    let mut payload = fixture("pre_tool_use_in_subagent");
    payload["tool_input"] = json!({ "command": "cd .claude/worktrees/alpha && cat /etc/hosts" });
    let ClaudeHook::PreToolUse(tool) = decode(payload).hook else {
        panic!("not PreToolUse");
    };

    assert_eq!(
        tool.paths,
        [
            PathBuf::from("/tmp/spike/repo/.claude/worktrees/alpha"),
            PathBuf::from("/etc/hosts"),
        ]
    );

    let mut git = fixture("pre_tool_use_in_subagent");
    git["tool_input"] =
        json!({ "command": "git -C .claude/worktrees/beta add -A && git -C /wt/gamma log" });
    let ClaudeHook::PreToolUse(tool) = decode(git).hook else {
        panic!("not PreToolUse");
    };
    assert_eq!(tool.subagent, Some(subagent()), "a subagent's own call");
    assert_eq!(
        tool.paths,
        [
            PathBuf::from("/tmp/spike/repo/.claude/worktrees/beta"),
            PathBuf::from("/wt/gamma"),
        ]
    );

    let mut edit = fixture("pre_tool_use_in_subagent");
    edit["tool_name"] = json!("Edit");
    edit["tool_input"] = json!({ "file_path": "src/lib.rs" });
    let ClaudeHook::PreToolUse(tool) = decode(edit).hook else {
        panic!("not PreToolUse");
    };
    assert_eq!(tool.paths, [PathBuf::from("/tmp/spike/repo/src/lib.rs")]);
}

#[test]
fn a_failed_tool_carries_its_error_and_whether_the_user_interrupted_it() {
    // Synthetic payload (see the fixtures' README).
    let ClaudeHook::PostToolUseFailure {
        tool,
        error,
        is_interrupt,
    } = decode(fixture("post_tool_use_failure_in_subagent")).hook
    else {
        panic!("not PostToolUseFailure");
    };

    assert_eq!(tool.tool_name, "Bash");
    assert_eq!(
        tool.tool_use_id.as_deref(),
        Some("toolu_01Qm7XbR2nT5vYc8LdWf3KzP")
    );
    assert_eq!(tool.subagent, Some(subagent()));
    assert!(error.expect("error").contains("No such file"));
    assert!(!is_interrupt);

    let mut interrupted = fixture("post_tool_use_failure_in_subagent");
    interrupted["is_interrupt"] = json!(true);
    let ClaudeHook::PostToolUseFailure { is_interrupt, .. } = decode(interrupted).hook else {
        panic!("not PostToolUseFailure");
    };
    assert!(is_interrupt);
}

#[test]
fn subagent_stop_points_at_its_transcript() {
    let ClaudeHook::SubagentStop {
        subagent: stopped,
        last_assistant_message,
        agent_transcript_path,
    } = decode(fixture("subagent_stop")).hook
    else {
        panic!("not SubagentStop");
    };

    assert_eq!(stopped, subagent());
    assert!(last_assistant_message.expect("message").contains("a.txt"));
    assert_eq!(
        agent_transcript_path,
        Some(PathBuf::from(format!(
            "/home/user/.claude/projects/-tmp-spike-repo/{CLAUDE_SESSION}/subagents/agent-{SUBAGENT_ID}.jsonl"
        )))
    );
}

#[test]
fn post_tool_use_of_the_agent_tool_ends_the_launch() {
    let ClaudeHook::PostToolUse { tool, agent, .. } = decode(fixture("post_tool_use_agent")).hook
    else {
        panic!("not PostToolUse");
    };

    assert!(tool.launches_subagent());
    assert_eq!(tool.subagent, None);
    let agent = agent.expect("the call's answer");
    assert!(agent.is_completed());
    assert_eq!(agent.agent_id.as_deref(), Some(SUBAGENT_ID));
}

/// The `Agent` call's `PostToolUse` with another `tool_response` (`None`: without one).
fn agent_answer(response: Option<Value>) -> Option<ClaudeAgentAnswer> {
    let mut payload = fixture("post_tool_use_agent");
    let fields = payload.as_object_mut().expect("an object");
    fields.remove("tool_response");
    if let Some(response) = response {
        fields.insert("tool_response".to_owned(), response);
    }
    let ClaudeHook::PostToolUse { agent, .. } = decode(payload).hook else {
        panic!("not PostToolUse");
    };
    agent
}

#[test]
fn an_agent_call_that_only_launched_its_subagent_is_not_completed() {
    // The shape of a background launch in real transcripts (`toolUseResult`).
    let launched = agent_answer(Some(json!({
        "isAsync": true,
        "status": "async_launched",
        "agentId": SUBAGENT_ID,
        "outputFile": "/tmp/tasks/a.output"
    })))
    .expect("an answer");

    assert!(!launched.is_completed());
    assert_eq!(launched.agent_id.as_deref(), Some(SUBAGENT_ID));
}

#[test]
fn an_agent_answer_of_another_shape_is_read_as_far_as_it_goes() {
    for unreadable in [
        None,
        Some(json!("done")),
        Some(json!([1])),
        Some(Value::Null),
    ] {
        assert_eq!(agent_answer(unreadable.clone()), None, "{unreadable:?}");
    }
    let partial = agent_answer(Some(json!({ "status": "completed", "agentId": 7 })));
    assert_eq!(
        partial,
        Some(ClaudeAgentAnswer {
            status: Some("completed".to_owned()),
            agent_id: None,
        })
    );
}

#[test]
fn only_an_agent_call_has_an_agent_answer() {
    let mut payload = fixture("post_tool_use_agent");
    payload["tool_name"] = json!("Bash");
    let ClaudeHook::PostToolUse { agent, .. } = decode(payload).hook else {
        panic!("not PostToolUse");
    };
    assert_eq!(agent, None);
}

#[test]
fn notification_of_a_permission_prompt() {
    assert_eq!(
        decode(fixture("notification_permission_prompt")).hook,
        ClaudeHook::Notification {
            message: Some("Claude needs your permission".to_owned()),
            notification_type: Some("permission_prompt".to_owned()),
        }
    );
}

#[test]
fn stop_and_session_end() {
    let ClaudeHook::Stop {
        last_assistant_message: Some(answer),
    } = decode(fixture("stop")).hook
    else {
        panic!("not a Stop with its answer");
    };
    assert!(answer.starts_with("Hay 2 archivos .txt"), "{answer}");
    assert_eq!(
        decode(fixture("session_end")).hook,
        ClaudeHook::SessionEnd {
            reason: Some("other".to_owned())
        }
    );
}

#[test]
fn unknown_fields_are_ignored_and_mistyped_ones_count_as_missing() {
    let mut payload = fixture("pre_tool_use_in_subagent");
    payload["a_field_from_a_newer_claude"] = json!({ "nested": [1, 2, 3] });
    payload["agent_type"] = json!(42);
    payload["cwd"] = json!(["not", "a", "path"]);

    let event = decode(payload);

    assert_eq!(event.cwd, None);
    let ClaudeHook::PreToolUse(tool) = event.hook else {
        panic!("not PreToolUse");
    };
    assert_eq!(
        tool.subagent,
        Some(ClaudeSubagent {
            agent_id: SUBAGENT_ID.to_owned(),
            agent_type: None,
        })
    );
}

#[test]
fn an_unknown_hook_event_is_kept_by_name() {
    let mut payload = fixture("stop");
    payload["hook_event_name"] = json!("PreCompact");

    assert_eq!(
        decode(payload).hook,
        ClaudeHook::Other {
            event_name: "PreCompact".to_owned()
        }
    );
}

#[test]
fn a_tool_hook_without_a_tool_name_is_kept_as_an_unknown_event() {
    let mut payload = fixture("pre_tool_use_in_subagent");
    payload.as_object_mut().expect("object").remove("tool_name");

    assert_eq!(
        decode(payload).hook,
        ClaudeHook::Other {
            event_name: "PreToolUse".to_owned()
        }
    );
}

// --- PermissionRequest (recorded from a real run of `claude 2.1.346`) ---

fn permission_request(payload: Value) -> ClaudePermissionRequest {
    let ClaudeHook::PermissionRequest(request) = decode(payload).hook else {
        panic!("not PermissionRequest");
    };
    request
}

#[test]
fn a_permission_request_carries_the_call_and_claudes_suggestions() {
    let request = permission_request(fixture("permission_request"));

    assert_eq!(request.tool_name, "Bash");
    assert_eq!(request.tool_input["command"], "python3 -c 'print(6*7)'");
    assert_eq!(request.permission_mode.as_deref(), Some("default"));
    assert_eq!(request.subagent, None);
    assert_eq!(
        request.suggestions,
        vec![json!({
            "type": "addRules",
            "rules": [{ "toolName": "Bash", "ruleContent": "python3 -c 'print(6*7)'" }],
            "behavior": "allow",
            "destination": "localSettings"
        })]
    );
    assert_eq!(
        request.awaiting, None,
        "a frame without a request id waits for nothing"
    );
}

#[test]
fn a_permission_request_inside_a_subagent_names_it() {
    let request = permission_request(fixture("permission_request_in_subagent"));

    assert_eq!(
        request.subagent,
        Some(ClaudeSubagent {
            agent_id: "a9f7d9df48e7b6959".to_owned(),
            agent_type: Some("general-purpose".to_owned()),
        })
    );
}

#[test]
fn questions_and_plans_come_as_permission_requests_without_suggestions() {
    let question = permission_request(fixture("permission_request_ask_user_question"));
    let plan = permission_request(fixture("permission_request_exit_plan_mode"));

    assert_eq!(question.tool_name, "AskUserQuestion");
    assert_eq!(
        question.tool_input["questions"][0]["question"],
        "¿Qué color prefieres?"
    );
    assert!(question.suggestions.is_empty());
    assert_eq!(plan.tool_name, "ExitPlanMode");
    assert!(
        plan.tool_input["plan"]
            .as_str()
            .is_some_and(|plan| plan.starts_with("# Plan"))
    );
    assert_eq!(plan.permission_mode.as_deref(), Some("plan"));
}

#[test]
fn the_tool_call_a_permission_was_asked_for_finishes_with_the_same_input() {
    let request = permission_request(fixture("permission_request"));
    let ClaudeHook::PostToolUse { tool, .. } =
        decode(fixture("post_tool_use_after_permission")).hook
    else {
        panic!("not PostToolUse");
    };

    assert_eq!(tool.tool_name, request.tool_name);
    assert_eq!(tool.tool_input, request.tool_input);
}

#[test]
fn a_permission_request_without_a_tool_name_is_kept_as_an_unknown_event() {
    let mut payload = fixture("permission_request");
    payload.as_object_mut().expect("object").remove("tool_name");

    assert_eq!(
        decode(payload).hook,
        ClaudeHook::Other {
            event_name: "PermissionRequest".to_owned()
        }
    );
}

const FORK_ID: &str = "ab0f0f1c2d3e4f5a6";

#[test]
fn a_fork_hook_without_an_agent_id_is_named_by_its_transcript_under_subagents() {
    // Synthetic payload (see the fixtures' README): the worst case of a background fork.
    let event = decode(fixture("pre_tool_use_in_fork"));
    let ClaudeHook::PreToolUse(tool) = &event.hook else {
        panic!("not PreToolUse");
    };

    assert_eq!(
        tool.subagent,
        Some(ClaudeSubagent {
            agent_id: FORK_ID.to_owned(),
            agent_type: Some("fork".to_owned()),
        })
    );
    assert!(!event.is_main_agent());
}

#[test]
fn a_hook_of_another_conversations_transcript_is_not_the_main_agents() {
    let mut payload = fixture("stop");
    payload["transcript_path"] = json!("/home/user/.claude/projects/-tmp-spike-repo/other.jsonl");

    let event = decode(payload);

    assert_eq!(event.hook.subagent(), None);
    assert!(!event.is_main_agent());
}

#[test]
fn hooks_of_the_main_agent_are_its_own_and_a_subagents_are_not() {
    assert!(decode(fixture("stop")).is_main_agent());
    assert!(decode(fixture("post_tool_use_enter_worktree")).is_main_agent());
    let mut no_transcript = fixture("stop");
    no_transcript
        .as_object_mut()
        .expect("object")
        .remove("transcript_path");
    assert!(
        decode(no_transcript).is_main_agent(),
        "nothing says otherwise"
    );
    assert!(!decode(fixture("pre_tool_use_in_subagent")).is_main_agent());
    assert!(!decode(fixture("subagent_stop")).is_main_agent());
}

#[test]
fn the_main_agent_entering_a_worktree_reports_it_as_its_cwd() {
    let event = decode(fixture("post_tool_use_enter_worktree"));
    let ClaudeHook::PostToolUse { tool, .. } = &event.hook else {
        panic!("not PostToolUse");
    };

    assert_eq!(tool.tool_name, "EnterWorktree");
    assert_eq!(tool.subagent, None);
    assert_eq!(
        event.cwd,
        Some(PathBuf::from("/tmp/spike/repo/.claude/worktrees/alpha"))
    );
}
