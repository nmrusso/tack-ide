use serde::Serialize;

use crate::application::mappers::assist_failure_kind_view::AssistFailureKindView;
use crate::domain::events::assist_progressed::AssistProgressed;
use crate::domain::model::assist_outcome::AssistOutcome;
use crate::domain::types::assist_progress::AssistProgress;

/// One step of a running request (`assist-progress`), by `kind`, with its `requestId`:
///
/// - `text`: more of the agent's text (append it);
/// - `tool`: the agent uses `tool` (`Read`, `Grep`, `Glob`, `shell`…) on `target` (a path
///   relative to the root, a pattern, a command), when it says which;
/// - `done` (last): `replacement` (Edit: the code that replaces the selection, or is inserted
///   at the cursor) or `markdown` (Ask);
/// - `error` (last): why it ended without a result, and a message saying what to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type, tauri_specta::Event)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[tauri_specta(event_name = "assist-progress")]
pub enum AssistProgressEvent {
    Text {
        #[serde(rename = "requestId")]
        request_id: String,
        text: String,
    },
    Tool {
        #[serde(rename = "requestId")]
        request_id: String,
        tool: String,
        target: Option<String>,
    },
    Done {
        #[serde(rename = "requestId")]
        request_id: String,
        replacement: Option<String>,
        markdown: Option<String>,
    },
    Error {
        #[serde(rename = "requestId")]
        request_id: String,
        error: AssistFailureKindView,
        message: String,
    },
}

impl From<&AssistProgressed> for AssistProgressEvent {
    fn from(event: &AssistProgressed) -> Self {
        let request_id = event.request_id.to_string();
        match &event.progress {
            AssistProgress::Text(text) => Self::Text {
                request_id,
                text: text.clone(),
            },
            AssistProgress::Tool { tool, target } => Self::Tool {
                request_id,
                tool: tool.clone(),
                target: target.clone(),
            },
            AssistProgress::Done(AssistOutcome::Replacement(code)) => Self::Done {
                request_id,
                replacement: Some(code.clone()),
                markdown: None,
            },
            AssistProgress::Done(AssistOutcome::Markdown(markdown)) => Self::Done {
                request_id,
                replacement: None,
                markdown: Some(markdown.clone()),
            },
            AssistProgress::Failed(failure) => Self::Error {
                request_id,
                error: failure.kind.into(),
                message: failure.message.clone(),
            },
        }
    }
}
