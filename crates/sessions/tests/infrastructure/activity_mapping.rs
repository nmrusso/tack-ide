//! What each provider signal means for a session, driven by the payloads `claude 2.1.346`
//! really sends (recorded from real runs) and Codex's `notify` payload, through the app's real
//! hook socket, the Provider module's decoding and the sessions' feed.

use std::path::Path;

use serde_json::{Value, json};
use sessions::{ActivityFeedItem, ReportedActivity, SessionActivity, SessionId, WaitReason};
use shared::EventSubscription;
use test_support::{TIMEOUT, wait_for_event};

use crate::hook_frames::{HookSocket, claude, codex};

const SPIKE_CLAUDE_SESSION: &str = "3f1c2a4e-5b6d-4e7f-8a9b-0c1d2e3f4a5b";

struct Mapping {
    hooks: HookSocket,
    reports: EventSubscription<ActivityFeedItem>,
    session: SessionId,
}

fn mapping() -> Mapping {
    let hooks = HookSocket::start();
    let reports = {
        // As the app does: the feed forwards on Tauri's runtime.
        let _runtime = tauri::async_runtime::handle().inner().enter();
        hooks.feed.subscribe()
    };
    Mapping {
        hooks,
        reports,
        session: SessionId::new(),
    }
}

impl Mapping {
    fn report(&mut self, provider: &str, payload: &Value) -> ReportedActivity {
        self.hooks
            .send(provider, &self.session.to_string(), payload);
        wait_for_event(&mut self.reports, TIMEOUT, |item| match item {
            ActivityFeedItem::Reported(report) => Some(report),
            _ => None,
        })
        .expect("no report")
    }

    fn claude(&mut self, payload: &Value) -> SessionActivity {
        self.report("claude", payload).activity
    }
}

/// `payload` with `field` set to `value`.
fn with(mut payload: Value, field: &str, value: Value) -> Value {
    payload[field] = value;
    payload
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_report_belongs_to_the_app_session_and_names_the_cli_session() {
    let mut mapping = mapping();

    let report = mapping.report("claude", &claude("stop"));

    assert_eq!(report.session_id, mapping.session);
    assert_eq!(
        report.provider_session_id.as_deref(),
        Some(SPIKE_CLAUDE_SESSION)
    );
    assert_eq!(report.cwd.as_deref(), Some(Path::new("/tmp/spike/repo")));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_prompt_tools_and_subagents_of_the_main_agent_are_work() {
    let mut mapping = mapping();

    for fixture in [
        "user_prompt_submit",
        "pre_tool_use_agent",
        "post_tool_use_agent",
        "subagent_start",
    ] {
        assert_eq!(
            mapping.claude(&claude(fixture)),
            SessionActivity::Working,
            "{fixture}"
        );
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn tool_hooks_inside_a_subagent_and_its_stop_change_nothing() {
    let mut mapping = mapping();

    for fixture in [
        "pre_tool_use_in_subagent",
        "post_tool_use_in_subagent",
        "post_tool_use_failure_in_subagent",
        "subagent_stop",
    ] {
        assert_eq!(
            mapping.claude(&claude(fixture)),
            SessionActivity::Noted,
            "{fixture}"
        );
    }
}

/// The (synthetic) failed-tool payload as the main agent's: no `agent_id`.
fn main_agent_failure(is_interrupt: bool) -> Value {
    let mut payload = claude("post_tool_use_failure_in_subagent");
    let fields = payload.as_object_mut().expect("object");
    fields.remove("agent_id");
    fields.remove("agent_type");
    fields.insert("is_interrupt".to_owned(), json!(is_interrupt));
    payload
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_failed_tool_of_the_main_agent_is_work_unless_the_user_interrupted_the_turn() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&main_agent_failure(false)),
        SessionActivity::Working
    );
    assert_eq!(
        mapping.claude(&main_agent_failure(true)),
        SessionActivity::Idle
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_permission_prompt_in_the_terminal_is_told_apart_from_the_request_itself() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&claude("notification_permission_prompt")),
        SessionActivity::Prompted
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_permission_request_of_the_main_agent_waits_for_the_user_at_once() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&claude("permission_request")),
        SessionActivity::Waiting(WaitReason::Permission)
    );
    assert_eq!(
        mapping.claude(&claude("permission_request_ask_user_question")),
        SessionActivity::Waiting(WaitReason::Question)
    );
    assert_eq!(
        mapping.claude(&claude("permission_request_exit_plan_mode")),
        SessionActivity::Waiting(WaitReason::PlanApproval)
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_permission_request_of_a_subagent_changes_nothing() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&claude("permission_request_in_subagent")),
        SessionActivity::Noted
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn other_notifications_by_type() {
    let mut mapping = mapping();
    let notification = claude("notification_permission_prompt");

    let cases = [
        (
            json!("elicitation_dialog"),
            SessionActivity::Waiting(WaitReason::Question),
        ),
        (json!("idle_prompt"), SessionActivity::Idle),
        (json!("auth_success"), SessionActivity::Noted),
        (
            json!("something_new"),
            SessionActivity::Waiting(WaitReason::Unknown),
        ),
        (Value::Null, SessionActivity::Waiting(WaitReason::Unknown)),
    ];
    for (notification_type, expected) in cases {
        let payload = with(
            notification.clone(),
            "notification_type",
            notification_type.clone(),
        );
        assert_eq!(mapping.claude(&payload), expected, "{notification_type}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn asking_the_user_a_question_or_to_approve_a_plan_waits_for_them() {
    let mut mapping = mapping();
    let pre_tool_use = claude("pre_tool_use_agent");

    assert_eq!(
        mapping.claude(&with(
            pre_tool_use.clone(),
            "tool_name",
            json!("AskUserQuestion")
        )),
        SessionActivity::Waiting(WaitReason::Question)
    );
    assert_eq!(
        mapping.claude(&with(pre_tool_use, "tool_name", json!("ExitPlanMode"))),
        SessionActivity::Waiting(WaitReason::PlanApproval)
    );
    assert_eq!(
        mapping.claude(&with(
            claude("post_tool_use_agent"),
            "tool_name",
            json!("AskUserQuestion")
        )),
        SessionActivity::Working,
        "answered"
    );
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn stop_is_idle() {
    let mut mapping = mapping();

    assert_eq!(mapping.claude(&claude("stop")), SessionActivity::Idle);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_started_resumed_or_cleared_session_starts_a_conversation() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&claude("session_start")),
        SessionActivity::Started
    );
    assert_eq!(
        mapping.claude(&claude("session_start_interactive")),
        SessionActivity::Started
    );
    for source in ["resume", "clear"] {
        let payload = with(claude("session_start"), "source", json!(source));
        assert_eq!(
            mapping.claude(&payload),
            SessionActivity::Started,
            "{source}"
        );
    }
    let compacted = with(claude("session_start"), "source", json!("compact"));
    assert_eq!(mapping.claude(&compacted), SessionActivity::Noted);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn session_end_ends_it_unless_the_cli_keeps_running() {
    let mut mapping = mapping();

    assert_eq!(
        mapping.claude(&claude("session_end")),
        SessionActivity::Ended
    );
    for reason in ["prompt_input_exit", "bypass_permissions_disabled"] {
        let payload = with(claude("session_end"), "reason", json!(reason));
        assert_eq!(mapping.claude(&payload), SessionActivity::Ended, "{reason}");
    }
    for reason in ["clear", "logout", "resume"] {
        let payload = with(claude("session_end"), "reason", json!(reason));
        assert_eq!(mapping.claude(&payload), SessionActivity::Noted, "{reason}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn an_unknown_hook_changes_nothing() {
    let mut mapping = mapping();
    let payload = with(claude("stop"), "hook_event_name", json!("PreCompact"));

    assert_eq!(mapping.claude(&payload), SessionActivity::Noted);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn codex_turn_complete_is_idle_and_names_its_thread() {
    let mut mapping = mapping();

    let report = mapping.report("codex", &codex("agent_turn_complete"));

    assert_eq!(report.activity, SessionActivity::Idle);
    assert_eq!(
        report.provider_session_id.as_deref(),
        Some("019b2c3d-4e5f-7a6b-8c9d-0e1f2a3b4c5d")
    );
    assert_eq!(report.cwd.as_deref(), Some(Path::new("/tmp/spike/repo")));
    let unknown = with(
        codex("agent_turn_complete"),
        "type",
        json!("approval-requested"),
    );
    assert_eq!(
        mapping.report("codex", &unknown).activity,
        SessionActivity::Noted
    );
}

const WORKTREE: &str = "/tmp/spike/repo/.claude/worktrees/alpha";

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_hook_fired_inside_a_subagent_names_no_folder_for_the_session() {
    let mut mapping = mapping();

    for fixture in [
        "pre_tool_use_in_subagent",
        "post_tool_use_in_subagent",
        "post_tool_use_failure_in_subagent",
        "permission_request_in_subagent",
        "subagent_start",
        "subagent_stop",
    ] {
        // A subagent working in a worktree (its own `cwd` there, its tool calls on its files).
        let in_worktree = with(claude(fixture), "cwd", json!(WORKTREE));
        let report = mapping.report("claude", &in_worktree);
        assert_eq!(report.cwd, None, "{fixture}");
    }
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_hook_of_the_main_agent_names_the_folder_it_works_in() {
    let mut mapping = mapping();
    let entered = with(claude("post_tool_use_agent"), "cwd", json!(WORKTREE));

    let report = mapping.report("claude", &entered);

    assert_eq!(report.cwd.as_deref(), Some(Path::new(WORKTREE)));
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_hook_of_the_main_agent_names_the_tool_it_was_about() {
    let mut mapping = mapping();

    let entered = mapping.report("claude", &claude("post_tool_use_enter_worktree"));
    let stopped = mapping.report("claude", &claude("stop"));

    assert_eq!(entered.cwd.as_deref(), Some(Path::new(WORKTREE)));
    assert_eq!(entered.tool.as_deref(), Some("EnterWorktree"));
    assert_eq!(stopped.tool, None);
}

#[test]
#[cfg_attr(
    not(unix),
    ignore = "Windows port T3: the hook's Unix socket (a named pipe on Windows)"
)]
fn a_fork_hook_without_an_agent_id_names_no_folder_and_no_tool_for_the_session() {
    let mut mapping = mapping();

    // Synthetic (see the fixtures' README): a background fork working in a worktree, its
    // payload without `agent_id`, its transcript under `subagents/`.
    let fork = mapping.report("claude", &claude("pre_tool_use_in_fork"));
    // Or naming the main transcript's folder but another conversation's file.
    let other_conversation = with(
        with(claude("stop"), "cwd", json!(WORKTREE)),
        "transcript_path",
        json!("/home/user/.claude/projects/-tmp-spike-repo/another-conversation.jsonl"),
    );
    let other = mapping.report("claude", &other_conversation);

    assert_eq!((fork.cwd, fork.tool), (None, None));
    assert_eq!(
        fork.activity,
        SessionActivity::Noted,
        "its work is not the session's"
    );
    assert_eq!(other.cwd, None);
}
