/// One readable entry of a subagent transcript. `line` is the 0-based line of the JSONL file it
/// comes from (one line may give several entries: a text and a tool call).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TranscriptEntry {
    /// What the subagent was asked (its prompt) or other user-side text.
    UserText { line: u32, text: String },
    /// What the subagent said.
    AssistantText { line: u32, text: String },
    /// A tool call, with its input summarized (`Bash: pnpm test`).
    ToolUse {
        line: u32,
        tool_use_id: Option<String>,
        name: String,
        summary: String,
    },
    /// What a tool returned, cut to a readable length (`truncated`).
    ToolResult {
        line: u32,
        tool_use_id: Option<String>,
        text: String,
        is_error: bool,
        truncated: bool,
    },
    /// A line not understood (not JSON, or an unknown kind): its raw text, cut.
    Raw {
        line: u32,
        text: String,
        truncated: bool,
    },
}
