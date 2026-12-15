use serde::Serialize;

use crate::domain::types::change_status::ChangeStatus;

/// A file's status for the UI (`A`/`M`/`D`/`R`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ChangeStatusView {
    Added,
    Modified,
    Deleted,
    Renamed,
}

impl From<ChangeStatus> for ChangeStatusView {
    fn from(status: ChangeStatus) -> Self {
        match status {
            ChangeStatus::Added => Self::Added,
            ChangeStatus::Modified => Self::Modified,
            ChangeStatus::Deleted => Self::Deleted,
            ChangeStatus::Renamed => Self::Renamed,
        }
    }
}
