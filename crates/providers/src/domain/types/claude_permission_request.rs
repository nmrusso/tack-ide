use std::time::Duration;

use serde_json::Value;

use crate::domain::types::claude_subagent::ClaudeSubagent;
use crate::domain::types::claude_tool::ClaudeTool;
use crate::domain::types::hook_request_id::HookRequestId;

/// A Claude `PermissionRequest` hook: the CLI is about to ask the user whether a tool call may
/// run. Its own prompt is on screen at the same time and whichever answers first wins; a background
/// subagent's shows only once the hook ended without a decision.
///
/// - `tool_input`: the call's input as Claude sent it (`Null` when missing). `AskUserQuestion`
///   carries its `questions`; `ExitPlanMode` its `plan`.
/// - `suggestions`: Claude's `permission_suggestions` ("always allow …" rules), raw, so they can
///   be sent back unchanged as `updatedPermissions`; empty when it offers none.
/// - `subagent`: set when a subagent asks (the payload carries `agent_id`).
/// - `awaiting`: the request id when the hook waits for the app's decision on its connection
///   (`HookDecisions`); `None` when it does not (the CLI's prompt is the only way to answer).
///
/// There is no `tool_use_id` (verified with 2.1.346): the call is matched by agent, tool and input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudePermissionRequest {
    pub tool_name: String,
    pub tool_input: Value,
    pub suggestions: Vec<Value>,
    pub permission_mode: Option<String>,
    pub subagent: Option<ClaudeSubagent>,
    pub awaiting: Option<HookRequestId>,
}

impl ClaudePermissionRequest {
    /// How long its hook (`tack-hook`) waits for the app's decision before it ends without one.
    pub const DECISION_WAIT: Duration = Duration::from_secs(3600);

    /// The tool asked for, when the app tells it apart.
    pub fn tool(&self) -> Option<ClaudeTool> {
        ClaudeTool::from_name(&self.tool_name)
    }
}
