use serde::Serialize;

use crate::domain::types::check_state::CheckState;

/// `CheckState` for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CheckStateView {
    Failing,
    Pending,
    Passing,
    Skipped,
}

impl From<CheckState> for CheckStateView {
    fn from(state: CheckState) -> Self {
        match state {
            CheckState::Failing => Self::Failing,
            CheckState::Pending => Self::Pending,
            CheckState::Passing => Self::Passing,
            CheckState::Skipped => Self::Skipped,
        }
    }
}
