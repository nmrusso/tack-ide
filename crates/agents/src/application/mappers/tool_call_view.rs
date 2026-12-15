use serde::Serialize;

use crate::domain::model::tool_call::ToolCall;

/// A tool call for the UI: `{ name: "Bash", summary: "pnpm test" }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ToolCallView {
    pub name: String,
    /// One line, at most 120 characters.
    pub summary: String,
}

impl From<&ToolCall> for ToolCallView {
    fn from(call: &ToolCall) -> Self {
        Self {
            name: call.name.clone(),
            summary: call.summary.clone(),
        }
    }
}
