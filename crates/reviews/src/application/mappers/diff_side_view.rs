use serde::{Deserialize, Serialize};

use crate::domain::types::diff_side::DiffSide;

/// A side of a diff, for the UI: `old` (before the change) or `new` (after it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum DiffSideView {
    Old,
    New,
}

impl From<DiffSide> for DiffSideView {
    fn from(side: DiffSide) -> Self {
        match side {
            DiffSide::Old => Self::Old,
            DiffSide::New => Self::New,
        }
    }
}

impl From<DiffSideView> for DiffSide {
    fn from(side: DiffSideView) -> Self {
        match side {
            DiffSideView::Old => Self::Old,
            DiffSideView::New => Self::New,
        }
    }
}
