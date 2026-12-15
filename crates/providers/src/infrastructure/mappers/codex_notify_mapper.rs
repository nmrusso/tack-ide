//! A Codex `notify` payload (the JSON Codex appends to the `notify` program's arguments) →
//! `CodexNotifyEvent`.
//!
//! Tolerant like `claude_hook_mapper`: unknown fields are ignored, a field of an unexpected type
//! counts as missing and an unknown `type` becomes `CodexNotification::Other`. Only a payload
//! that is not an object or has no `type` is rejected.

use std::path::PathBuf;

use serde_json::{Map, Value};

use crate::domain::types::codex_notification::CodexNotification;
use crate::domain::types::codex_notify_event::CodexNotifyEvent;
use crate::infrastructure::mappers::hook_frame_error::HookFrameError;

pub(crate) fn from_payload(payload: &Value) -> Result<CodexNotifyEvent, HookFrameError> {
    let fields = payload
        .as_object()
        .ok_or(HookFrameError::PayloadNotAnObject)?;
    let notification_type =
        text(fields, "type").ok_or(HookFrameError::PayloadWithoutField("type"))?;
    let notification = match notification_type.as_str() {
        "agent-turn-complete" => CodexNotification::AgentTurnComplete {
            last_assistant_message: text(fields, "last-assistant-message"),
        },
        _ => CodexNotification::Other { notification_type },
    };
    Ok(CodexNotifyEvent {
        thread_id: text(fields, "thread-id"),
        turn_id: text(fields, "turn-id"),
        cwd: text(fields, "cwd").map(PathBuf::from),
        notification,
    })
}

fn text(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).map(str::to_owned)
}
