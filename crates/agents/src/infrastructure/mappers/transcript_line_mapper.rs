//! One line of a Claude subagent transcript (JSONL) → its readable entries. Tolerant: a line
//! that is not JSON, or of an unknown kind, becomes `Raw`; bookkeeping lines (attachments, API
//! request records) and thinking blocks give nothing.
//!
//! Shape (claude 2.1.346): `{"type": "user" | "assistant", "message": {"content": "<text>" |
//! [{"type": "text", "text"}, {"type": "tool_use", "id", "name", "input"},
//! {"type": "tool_result", "tool_use_id", "content": "<text>" | [blocks], "is_error"}]}}`.

use serde_json::Value;

use crate::domain::model::tool_call::ToolCall;
use crate::domain::types::transcript_entry::TranscriptEntry;

/// Characters kept of a message's text.
pub(crate) const TEXT_MAX: usize = 20_000;
/// Characters kept of a tool's result.
pub(crate) const RESULT_MAX: usize = 2_000;
/// Characters kept of a line not understood.
pub(crate) const RAW_MAX: usize = 500;

/// Line kinds that are bookkeeping, not conversation.
const BOOKKEEPING: [&str; 6] = [
    "attachment",
    "api-request",
    "api-request-blob",
    "api-request-shape",
    "file-history-snapshot",
    "summary",
];

/// Block kinds that are not shown.
const HIDDEN_BLOCKS: [&str; 3] = ["thinking", "redacted_thinking", "image"];

pub(crate) fn entries(line: u32, text: &str) -> Vec<TranscriptEntry> {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return vec![raw(line, text)];
    };
    let user = match value.get("type").and_then(Value::as_str) {
        Some("user") => true,
        Some("assistant") => false,
        Some(kind) if BOOKKEEPING.contains(&kind) => return Vec::new(),
        _ => return vec![raw(line, text)],
    };
    match value.pointer("/message/content") {
        Some(Value::String(content)) => text_entry(line, user, content).into_iter().collect(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|block| block_entry(line, user, block))
            .collect(),
        _ => vec![raw(line, text)],
    }
}

fn block_entry(line: u32, user: bool, block: &Value) -> Option<TranscriptEntry> {
    let text_of = |key: &str| block.get(key).and_then(Value::as_str);
    match text_of("type") {
        Some("text") => text_entry(line, user, text_of("text").unwrap_or_default()),
        Some("tool_use") => {
            let name = text_of("name").unwrap_or_default();
            let call = ToolCall::new(name, block.get("input").unwrap_or(&Value::Null));
            Some(TranscriptEntry::ToolUse {
                line,
                tool_use_id: text_of("id").map(str::to_owned),
                name: call.name,
                summary: call.summary,
            })
        }
        Some("tool_result") => {
            let content = result_text(block.get("content"));
            let (text, truncated) = cut(&content, RESULT_MAX);
            Some(TranscriptEntry::ToolResult {
                line,
                tool_use_id: text_of("tool_use_id").map(str::to_owned),
                text,
                is_error: block
                    .get("is_error")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                truncated,
            })
        }
        Some(kind) if HIDDEN_BLOCKS.contains(&kind) => None,
        _ => Some(raw(line, &block.to_string())),
    }
}

fn text_entry(line: u32, user: bool, text: &str) -> Option<TranscriptEntry> {
    if text.trim().is_empty() {
        return None;
    }
    let (text, _) = cut(text, TEXT_MAX);
    Some(if user {
        TranscriptEntry::UserText { line, text }
    } else {
        TranscriptEntry::AssistantText { line, text }
    })
}

/// A tool result's content: its text, or its text blocks joined (`[image]` for an image).
fn result_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(blocks)) => blocks
            .iter()
            .filter_map(|block| match block.get("type").and_then(Value::as_str) {
                Some("text") => block.get("text").and_then(Value::as_str).map(str::to_owned),
                Some("image") => Some("[image]".to_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn raw(line: u32, text: &str) -> TranscriptEntry {
    let (text, truncated) = cut(text.trim_end(), RAW_MAX);
    TranscriptEntry::Raw {
        line,
        text,
        truncated,
    }
}

/// `text` cut to `max` characters, and whether it was cut.
fn cut(text: &str, max: usize) -> (String, bool) {
    match text.char_indices().nth(max) {
        Some((end, _)) => (text[..end].to_owned(), true),
        None => (text.to_owned(), false),
    }
}
