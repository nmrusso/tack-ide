use serde::Serialize;

use crate::domain::types::terminal_status::TerminalStatus;

/// `TerminalStatus` for the UI: `{ state: "running" }` or `{ state: "exited", code }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum TerminalStatusView {
    Running,
    Exited { code: u32 },
}

impl From<TerminalStatus> for TerminalStatusView {
    fn from(status: TerminalStatus) -> Self {
        match status {
            TerminalStatus::Running => Self::Running,
            TerminalStatus::Exited { code } => Self::Exited { code },
        }
    }
}
