use std::path::PathBuf;

use serde_json::Value;

use crate::domain::types::claude_subagent::ClaudeSubagent;
use crate::domain::types::claude_tool::ClaudeTool;

/// One tool call as `PreToolUse` / `PostToolUse` report it.
///
/// `tool_input` is the tool's input as Claude sent it (e.g. `{"command": "pnpm test"}` for
/// `Bash`; `{"description", "prompt", "subagent_type"}` for `Agent`), `Null` when missing.
/// `subagent` is set when the call was made inside a subagent (the payload carries `agent_id`).
/// `paths` are the folders and files the call works on, absolute, in the order it touches them
/// (relative ones resolved against the hook's `cwd`; see `tool_call_paths`), worked out when the
/// payload is decoded, for attributing work to a worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeToolUse {
    pub tool_name: String,
    pub tool_use_id: Option<String>,
    pub tool_input: Value,
    pub subagent: Option<ClaudeSubagent>,
    pub paths: Vec<PathBuf>,
}

impl ClaudeToolUse {
    /// The tool called, when the app tells it apart.
    pub fn tool(&self) -> Option<ClaudeTool> {
        ClaudeTool::from_name(&self.tool_name)
    }

    /// The `Agent` tool: the main agent launching a subagent.
    pub fn launches_subagent(&self) -> bool {
        self.tool() == Some(ClaudeTool::Agent)
    }

    /// Made by a subagent rather than by the session's main agent.
    pub fn is_in_subagent(&self) -> bool {
        self.subagent.is_some()
    }
}
