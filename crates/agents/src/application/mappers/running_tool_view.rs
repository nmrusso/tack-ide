use serde::Serialize;

use crate::domain::types::running_tool::RunningTool;

/// The tool a subagent is running, and since when its time counts (ms since the Unix epoch): its
/// call, or the user's answer when it waited for one.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RunningToolView {
    pub name: String,
    pub summary: String,
    pub since: f64,
}

impl From<&RunningTool> for RunningToolView {
    fn from(tool: &RunningTool) -> Self {
        Self {
            name: tool.call.name.clone(),
            summary: tool.call.summary.clone(),
            since: tool.since.as_ui_millis(),
        }
    }
}
