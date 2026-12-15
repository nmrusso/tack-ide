use serde::Serialize;

use crate::application::mappers::tool_call_view::ToolCallView;
use crate::domain::types::agent_status::AgentStatus;

/// `AgentStatus` for the UI: `{ state: "running" | "done" }`, `{ state: "waiting", since }`,
/// `{ state: "stalled", tool, since }`, `{ state: "silent", since }` or `{ state: "failed", reason }` (times in ms since the epoch).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum AgentStatusView {
    Running,
    /// A request of it waits for the user's answer since `since`; the request itself is in the
    /// inbox (`PendingRequestView.agentId`).
    Waiting {
        since: f64,
    },
    /// One tool has been running longer than the threshold.
    Stalled {
        tool: ToolCallView,
        since: f64,
    },
    /// No tool running and no activity since `since`, longer than the threshold.
    Silent {
        since: f64,
    },
    Done,
    Failed {
        reason: String,
    },
}

impl AgentStatusView {
    /// Running, waiting, stalled or silent: the subagent has not ended.
    pub fn is_live(&self) -> bool {
        matches!(
            self,
            Self::Running | Self::Waiting { .. } | Self::Stalled { .. } | Self::Silent { .. }
        )
    }
}

impl From<&AgentStatus> for AgentStatusView {
    fn from(status: &AgentStatus) -> Self {
        match status {
            AgentStatus::Running => Self::Running,
            AgentStatus::Waiting { since } => Self::Waiting {
                since: since.as_ui_millis(),
            },
            AgentStatus::Stalled { tool, since } => Self::Stalled {
                tool: tool.into(),
                since: since.as_ui_millis(),
            },
            AgentStatus::Silent { since } => Self::Silent {
                since: since.as_ui_millis(),
            },
            AgentStatus::Done => Self::Done,
            AgentStatus::Failed { reason } => Self::Failed {
                reason: reason.clone(),
            },
        }
    }
}
