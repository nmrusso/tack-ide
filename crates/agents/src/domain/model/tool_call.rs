use serde_json::Value;

use crate::domain::services::tool_input_summary;

/// A tool call as the user reads it: the tool's name and a one-line summary of its input
/// (`Bash` + `pnpm test`, `Read` + the file path…).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub name: String,
    pub summary: String,
}

impl ToolCall {
    /// The call of `name` with `input` (the tool's raw JSON input).
    pub fn new(name: &str, input: &Value) -> Self {
        Self {
            name: name.to_owned(),
            summary: tool_input_summary::of(name, input),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_call_summarizes_its_input() {
        let call = ToolCall::new("Bash", &json!({ "command": "pnpm test" }));
        assert_eq!(call.name, "Bash");
        assert_eq!(call.summary, "pnpm test");
    }
}
