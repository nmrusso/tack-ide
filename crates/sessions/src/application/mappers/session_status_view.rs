use serde::Serialize;

use crate::application::mappers::launch_failure_view::LaunchFailureView;
use crate::application::mappers::wait_reason_view::WaitReasonView;
use crate::domain::types::session_status::SessionStatus;

/// `SessionStatus` for the UI: `{ state: "starting" | "running" | "working" | "idle" |
/// "interrupted" }`, `{ state: "waiting", reason }`, `{ state: "exited", code }` or
/// `{ state: "failed", failure }` (`failure.kind` says why; see `LaunchFailureView`). `running`: the CLI runs but has not said yet what it does.
/// `interrupted`: its CLI was live when the app quit and nothing runs it now (the session can be
/// restored).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SessionStatusView {
    Starting,
    Running,
    Working,
    Waiting { reason: WaitReasonView },
    Idle,
    Exited { code: u32 },
    Failed { failure: LaunchFailureView },
    Interrupted,
}

impl From<&SessionStatus> for SessionStatusView {
    fn from(status: &SessionStatus) -> Self {
        match status {
            SessionStatus::Starting => Self::Starting,
            SessionStatus::Running => Self::Running,
            SessionStatus::Working => Self::Working,
            SessionStatus::Waiting { reason } => Self::Waiting {
                reason: (*reason).into(),
            },
            SessionStatus::Idle => Self::Idle,
            SessionStatus::Exited { code } => Self::Exited { code: *code },
            SessionStatus::Failed { failure } => Self::Failed {
                failure: failure.into(),
            },
            SessionStatus::Interrupted => Self::Interrupted,
        }
    }
}
