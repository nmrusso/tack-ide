//! A provider signal (Provider module contract) → what it means for the session.
//!
//! Claude hooks (TECHNICAL.md §3.5 Provider, Status; payloads of `claude 2.1.346`):
//!
//! | Hook | Activity |
//! | ---- | -------- |
//! | `UserPromptSubmit`, `SubagentStart` | Working |
//! | `PreToolUse` / `PostToolUse` of the main agent | Working |
//! | `PreToolUse` of `AskUserQuestion` / `ExitPlanMode` | Waiting: Question / PlanApproval (the CLI shows the question or the plan and waits) |
//! | `PostToolUseFailure` of the main agent | Working; Idle when the user interrupted it (`is_interrupt`: Esc ends the turn) |
//! | `PermissionRequest` of the main agent | Waiting: Permission, or Question / PlanApproval for `AskUserQuestion` / `ExitPlanMode` (the CLI's prompt shows at once; the `Notification` comes seconds later) |
//! | tool hooks and `PermissionRequest` inside a subagent, `SubagentStop` | Noted (the main agent's own hooks set its status; a background subagent must not flip an idle session to working) |
//! | `Notification` | by `notification_type`: `permission_prompt` (recorded; some seconds after a prompt shows, the main agent's or a subagent's) → Prompted (waiting for a permission); `elicitation_dialog` → Waiting: Question; `idle_prompt` (the prompt waited 60 s for the user) → Idle; `auth_success` → Noted; any other or none → Waiting: Unknown |
//! | `Stop` | Idle |
//! | `SessionStart` | `startup` / `clear` → Started, `resume` → Resumed (idle: the prompt waits for the user; its `session_id` becomes the session's CLI session id, new after `/clear`; a `--resume` that finds no conversation fires none); others (`compact`) → Noted |
//! | `SessionEnd` | Ended, except `clear` / `logout` / `resume` (the CLI keeps running) → Noted |
//! | unknown hooks | Noted |
//!
//! Codex `notify`: `agent-turn-complete` → Idle; unknown types → Noted.
//!
//! A waiting hook that ended (`HookRequestClosed`) is not session activity: no report.
//!
//! The folder a report names (`cwd`) is where the session's **main agent** works, and `tool`
//! the main agent's tool the hook was about (what moved it, if it moved): a hook that is not the
//! main agent's (`ClaudeHookEvent::is_main_agent`: its payload carries `agent_id`, or its
//! transcript is a subagent's or a fork's) names neither, whatever its `cwd`, so a subagent
//! working in a worktree never moves the session (TECHNICAL.md §3.5 Project, "Following the
//! session").
//!
//! Only `permission_prompt` was seen in a real run of `claude 2.1.346`; the
//! other notification types come from Claude Code's hooks documentation.

use providers::{
    ActivityReported, ClaudeHook, ClaudeHookEvent, ClaudePermissionRequest, ClaudeTool,
    ClaudeToolUse, CodexNotification, CodexNotifyEvent, ProviderActivity,
};

use crate::domain::types::report_order::ReportOrder;
use crate::domain::types::reported_activity::ReportedActivity;
use crate::domain::types::session_activity::SessionActivity;
use crate::domain::types::wait_reason::WaitReason;

/// `None` for what is not session activity (a closed hook request).
pub(crate) fn to_session(reported: &ActivityReported) -> Option<ReportedActivity> {
    let session_id = reported.session_id;
    let (provider_session_id, cwd, tool, activity) = match &reported.activity {
        ProviderActivity::Claude(event) => {
            let main_agent = event.is_main_agent();
            (
                event.claude_session_id.clone(),
                event.cwd.clone().filter(|_| main_agent),
                tool_name(&event.hook).filter(|_| main_agent),
                claude(event),
            )
        }
        ProviderActivity::Codex(event) => (
            event.thread_id.clone(),
            event.cwd.clone(),
            None,
            codex(event),
        ),
        ProviderActivity::HookRequestClosed { .. } => return None,
    };
    Some(ReportedActivity {
        session_id,
        provider_session_id,
        cwd,
        tool,
        at: reported.at,
        fired: reported.fired.map(|stamp| ReportOrder {
            at: stamp.fired_at,
            seq: stamp.seq,
        }),
        activity,
    })
}

/// The tool a hook is about (a tool hook's or a permission request's `tool_name`).
fn tool_name(hook: &ClaudeHook) -> Option<String> {
    match hook {
        ClaudeHook::PreToolUse(tool)
        | ClaudeHook::PostToolUse { tool, .. }
        | ClaudeHook::PostToolUseFailure { tool, .. } => Some(tool.tool_name.clone()),
        ClaudeHook::PermissionRequest(request) => Some(request.tool_name.clone()),
        _ => None,
    }
}

fn claude(event: &ClaudeHookEvent) -> SessionActivity {
    match &event.hook {
        ClaudeHook::UserPromptSubmit | ClaudeHook::SubagentStart(_) => SessionActivity::Working,
        ClaudeHook::PreToolUse(tool) => before_tool(tool),
        ClaudeHook::PostToolUse { tool, .. } if !tool.is_in_subagent() => SessionActivity::Working,
        ClaudeHook::PostToolUseFailure {
            tool, is_interrupt, ..
        } if !tool.is_in_subagent() => {
            if *is_interrupt {
                SessionActivity::Idle
            } else {
                SessionActivity::Working
            }
        }
        ClaudeHook::PermissionRequest(request) => permission_request(request),
        ClaudeHook::Notification {
            notification_type, ..
        } => notification(notification_type.as_deref()),
        ClaudeHook::Stop { .. } => SessionActivity::Idle,
        ClaudeHook::SessionStart { source } => match source.as_deref() {
            Some("startup" | "clear") => SessionActivity::Started,
            Some("resume") => SessionActivity::Resumed,
            _ => SessionActivity::Noted,
        },
        ClaudeHook::SessionEnd { reason } => match reason.as_deref() {
            Some("clear" | "logout" | "resume") => SessionActivity::Noted,
            _ => SessionActivity::Ended,
        },
        ClaudeHook::PostToolUse { .. }
        | ClaudeHook::PostToolUseFailure { .. }
        | ClaudeHook::SubagentStop { .. }
        | ClaudeHook::Other { .. } => SessionActivity::Noted,
    }
}

fn before_tool(tool: &ClaudeToolUse) -> SessionActivity {
    if tool.is_in_subagent() {
        return SessionActivity::Noted;
    }
    wait_for(tool.tool()).map_or(SessionActivity::Working, SessionActivity::Waiting)
}

fn permission_request(request: &ClaudePermissionRequest) -> SessionActivity {
    if request.subagent.is_some() {
        return SessionActivity::Noted;
    }
    SessionActivity::Waiting(wait_for(request.tool()).unwrap_or(WaitReason::Permission))
}

/// What the main agent waits for once it calls `tool`, if anything: the CLI shows the
/// questions of `AskUserQuestion` or the plan of `ExitPlanMode` and waits for the user.
fn wait_for(tool: Option<ClaudeTool>) -> Option<WaitReason> {
    match tool? {
        ClaudeTool::AskUserQuestion => Some(WaitReason::Question),
        ClaudeTool::ExitPlanMode => Some(WaitReason::PlanApproval),
        _ => None,
    }
}

fn notification(notification_type: Option<&str>) -> SessionActivity {
    match notification_type {
        Some("permission_prompt") => SessionActivity::Prompted,
        Some("elicitation_dialog") => SessionActivity::Waiting(WaitReason::Question),
        Some("idle_prompt") => SessionActivity::Idle,
        Some("auth_success") => SessionActivity::Noted,
        _ => SessionActivity::Waiting(WaitReason::Unknown),
    }
}

fn codex(event: &CodexNotifyEvent) -> SessionActivity {
    match event.notification {
        CodexNotification::AgentTurnComplete { .. } => SessionActivity::Idle,
        CodexNotification::Other { .. } => SessionActivity::Noted,
    }
}
