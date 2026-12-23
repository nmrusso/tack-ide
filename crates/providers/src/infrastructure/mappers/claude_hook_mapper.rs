//! A Claude hook payload (stdin of a hook command) → `ClaudeHookEvent`.
//!
//! Tolerant on purpose (Claude adds fields between versions): unknown fields are ignored, a
//! field of an unexpected type counts as missing, and an event that lacks what its variant needs
//! (e.g. `PreToolUse` without `tool_name`) or that the app does not know becomes
//! `ClaudeHook::Other`. Only a payload that is not an object or has no `hook_event_name` is
//! rejected.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::domain::services::tool_call_paths;
use crate::domain::types::claude_agent_answer::ClaudeAgentAnswer;
use crate::domain::types::claude_hook::ClaudeHook;
use crate::domain::types::claude_hook_event::ClaudeHookEvent;
use crate::domain::types::claude_permission_request::ClaudePermissionRequest;
use crate::domain::types::claude_subagent::ClaudeSubagent;
use crate::domain::types::claude_tool_use::ClaudeToolUse;
use crate::infrastructure::mappers::hook_frame_error::HookFrameError;

pub(crate) fn from_payload(payload: &Value) -> Result<ClaudeHookEvent, HookFrameError> {
    let fields = Fields(
        payload
            .as_object()
            .ok_or(HookFrameError::PayloadNotAnObject)?,
    );
    let event_name = fields
        .text("hook_event_name")
        .ok_or(HookFrameError::PayloadWithoutField("hook_event_name"))?;
    let cwd = fields.path("cwd");
    let hook =
        hook(&fields, &event_name, cwd.as_deref()).unwrap_or(ClaudeHook::Other { event_name });
    Ok(ClaudeHookEvent {
        claude_session_id: fields.text("session_id"),
        transcript_path: fields.path("transcript_path"),
        cwd,
        hook,
    })
}

fn hook(fields: &Fields<'_>, event_name: &str, cwd: Option<&Path>) -> Option<ClaudeHook> {
    match event_name {
        "SessionStart" => Some(ClaudeHook::SessionStart {
            source: fields.text("source"),
        }),
        "UserPromptSubmit" => Some(ClaudeHook::UserPromptSubmit),
        "PreToolUse" => tool_use(fields, cwd).map(ClaudeHook::PreToolUse),
        "PostToolUse" => tool_use(fields, cwd).map(|tool| ClaudeHook::PostToolUse {
            agent: tool
                .launches_subagent()
                .then(|| agent_answer(fields))
                .flatten(),
            tool,
            duration_ms: fields.0.get("duration_ms").and_then(Value::as_u64),
        }),
        "PostToolUseFailure" => tool_use(fields, cwd).map(|tool| ClaudeHook::PostToolUseFailure {
            tool,
            error: fields.text("error"),
            is_interrupt: fields
                .0
                .get("is_interrupt")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }),
        "PermissionRequest" => permission_request(fields).map(ClaudeHook::PermissionRequest),
        "Notification" => Some(ClaudeHook::Notification {
            message: fields.text("message"),
            notification_type: fields.text("notification_type"),
        }),
        "Stop" => Some(ClaudeHook::Stop {
            last_assistant_message: fields.text("last_assistant_message"),
        }),
        "SubagentStart" => subagent(fields).map(ClaudeHook::SubagentStart),
        "SubagentStop" => subagent(fields).map(|subagent| ClaudeHook::SubagentStop {
            subagent,
            last_assistant_message: fields.text("last_assistant_message"),
            agent_transcript_path: fields.path("agent_transcript_path"),
        }),
        "SessionEnd" => Some(ClaudeHook::SessionEnd {
            reason: fields.text("reason"),
        }),
        _ => None,
    }
}

/// The tool call, with the paths it works on (`tool_call_paths`, relative ones against `cwd`).
fn tool_use(fields: &Fields<'_>, cwd: Option<&Path>) -> Option<ClaudeToolUse> {
    let mut tool = ClaudeToolUse {
        tool_name: fields.text("tool_name")?,
        tool_use_id: fields.text("tool_use_id"),
        tool_input: fields.0.get("tool_input").cloned().unwrap_or(Value::Null),
        subagent: subagent(fields),
        paths: Vec::new(),
    };
    tool.paths = tool_call_paths::of(&tool, cwd);
    Some(tool)
}

/// What an `Agent` call answered (`tool_response`); `None` when it is not an object.
fn agent_answer(fields: &Fields<'_>) -> Option<ClaudeAgentAnswer> {
    let answer = Fields(fields.0.get("tool_response")?.as_object()?);
    Some(ClaudeAgentAnswer {
        status: answer.text("status"),
        agent_id: answer.text("agentId"),
    })
}

/// The request, not awaited yet (the envelope says whether its hook waits for a decision).
fn permission_request(fields: &Fields<'_>) -> Option<ClaudePermissionRequest> {
    Some(ClaudePermissionRequest {
        tool_name: fields.text("tool_name")?,
        tool_input: fields.0.get("tool_input").cloned().unwrap_or(Value::Null),
        suggestions: fields
            .0
            .get("permission_suggestions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        permission_mode: fields.text("permission_mode"),
        subagent: subagent(fields),
        awaiting: None,
    })
}

/// Present when the hook fired inside a subagent: its payload names an `agent_id`, or (a
/// background fork that names none) its `transcript_path` is a subagent's transcript
/// (`<session>/subagents/agent-<id>.jsonl`), whose `<id>` it takes.
fn subagent(fields: &Fields<'_>) -> Option<ClaudeSubagent> {
    let agent_type = fields.text("agent_type");
    match fields.text("agent_id") {
        Some(agent_id) => Some(ClaudeSubagent {
            agent_id,
            agent_type,
        }),
        None => ClaudeSubagent::of_transcript(&fields.path("transcript_path")?, agent_type),
    }
}

struct Fields<'a>(&'a serde_json::Map<String, Value>);

impl Fields<'_> {
    fn text(&self, key: &str) -> Option<String> {
        self.0.get(key).and_then(Value::as_str).map(str::to_owned)
    }

    fn path(&self, key: &str) -> Option<PathBuf> {
        self.text(key).map(PathBuf::from)
    }
}
