use serde::Serialize;

use crate::domain::types::checks_state::ChecksState;

/// `ChecksState` for the UI (the CI icon): `none` when there is no check that counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ChecksStateView {
    Failing,
    Pending,
    Passing,
    None,
}

impl From<ChecksState> for ChecksStateView {
    fn from(state: ChecksState) -> Self {
        match state {
            ChecksState::Failing => Self::Failing,
            ChecksState::Pending => Self::Pending,
            ChecksState::Passing => Self::Passing,
            ChecksState::None => Self::None,
        }
    }
}
