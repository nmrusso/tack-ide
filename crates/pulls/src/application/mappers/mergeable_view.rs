use serde::Serialize;

use crate::domain::types::mergeable::Mergeable;

/// `Mergeable` for the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum MergeableView {
    Mergeable,
    Conflicting,
    Unknown,
}

impl From<Mergeable> for MergeableView {
    fn from(mergeable: Mergeable) -> Self {
        match mergeable {
            Mergeable::Mergeable => Self::Mergeable,
            Mergeable::Conflicting => Self::Conflicting,
            Mergeable::Unknown => Self::Unknown,
        }
    }
}
