use serde::Serialize;

use crate::domain::types::run_status::RunStatus;

/// A run's status, for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RunStatusView {
    Running,
    /// Asked to stop; its exit has not arrived yet.
    Stopping,
    /// Being restarted: its new process is not spawned yet.
    Restarting,
    /// Ended by itself (`exitCode`).
    Exited,
    /// Ended because the user stopped it.
    Stopped,
    /// Could not be started (`failure`).
    Failed,
}

impl From<&RunStatus> for RunStatusView {
    fn from(status: &RunStatus) -> Self {
        match status {
            RunStatus::Running => Self::Running,
            RunStatus::Stopping => Self::Stopping,
            RunStatus::Restarting => Self::Restarting,
            RunStatus::Exited { .. } => Self::Exited,
            RunStatus::Stopped => Self::Stopped,
            RunStatus::Failed { .. } => Self::Failed,
        }
    }
}
