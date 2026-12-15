use shared::Timestamp;

use crate::domain::model::tool_call::ToolCall;

/// A tool a subagent is running: which call, when it was called, and since when its time counts
/// (the call, or the end of the last wait for the user: the time the user took is not the tool's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningTool {
    pub tool_use_id: Option<String>,
    pub call: ToolCall,
    pub started_at: Timestamp,
    pub since: Timestamp,
}
