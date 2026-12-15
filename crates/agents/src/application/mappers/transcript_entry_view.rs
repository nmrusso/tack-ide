use serde::Serialize;

use crate::domain::types::transcript_entry::TranscriptEntry;

/// One readable transcript entry, by `kind`: `userText`, `assistantText`, `toolUse`,
/// `toolResult` or `raw` (a line not understood). `line` is its 0-based JSONL line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TranscriptEntryView {
    UserText {
        line: u32,
        text: String,
    },
    AssistantText {
        line: u32,
        text: String,
    },
    ToolUse {
        line: u32,
        tool_use_id: Option<String>,
        name: String,
        summary: String,
    },
    ToolResult {
        line: u32,
        tool_use_id: Option<String>,
        text: String,
        is_error: bool,
        truncated: bool,
    },
    Raw {
        line: u32,
        text: String,
        truncated: bool,
    },
}

impl From<&TranscriptEntry> for TranscriptEntryView {
    fn from(entry: &TranscriptEntry) -> Self {
        match entry.clone() {
            TranscriptEntry::UserText { line, text } => Self::UserText { line, text },
            TranscriptEntry::AssistantText { line, text } => Self::AssistantText { line, text },
            TranscriptEntry::ToolUse {
                line,
                tool_use_id,
                name,
                summary,
            } => Self::ToolUse {
                line,
                tool_use_id,
                name,
                summary,
            },
            TranscriptEntry::ToolResult {
                line,
                tool_use_id,
                text,
                is_error,
                truncated,
            } => Self::ToolResult {
                line,
                tool_use_id,
                text,
                is_error,
                truncated,
            },
            TranscriptEntry::Raw {
                line,
                text,
                truncated,
            } => Self::Raw {
                line,
                text,
                truncated,
            },
        }
    }
}
