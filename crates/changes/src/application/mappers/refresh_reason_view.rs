use serde::{Deserialize, Serialize};

use crate::domain::types::refresh_reason::RefreshReason;

/// Why a worktree's changes may be different now: its index, its `HEAD`, a ref of the repository (a
/// commit, a push, a fetch) or its files changed, or the user asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RefreshReasonView {
    Index,
    Head,
    Refs,
    WorkingTree,
    OnDemand,
}

impl From<RefreshReason> for RefreshReasonView {
    fn from(reason: RefreshReason) -> Self {
        match reason {
            RefreshReason::Index => Self::Index,
            RefreshReason::Head => Self::Head,
            RefreshReason::Refs => Self::Refs,
            RefreshReason::WorkingTree => Self::WorkingTree,
            RefreshReason::OnDemand => Self::OnDemand,
        }
    }
}
