use providers::HookStamp;
use serde_json::Value;

/// A tool call that ran or failed (`PostToolUse` / `PostToolUseFailure`): by whom (`agent_id`,
/// `None` for the main agent), which tool, with what input, and when its hook fired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedToolCall {
    pub agent_id: Option<String>,
    pub tool_name: String,
    pub tool_input: Value,
    pub fired: Option<HookStamp>,
}
