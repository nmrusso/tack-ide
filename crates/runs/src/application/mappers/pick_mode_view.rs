use serde::{Deserialize, Serialize};

use crate::domain::types::pick_mode::PickMode;

/// What a preview's picking marks (both ways).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PickModeView {
    /// Element mode: hover highlights an element (selector, classes, size), a click marks it.
    Element,
    /// Capture mode: a drag marks a region.
    Region,
}

impl From<PickModeView> for PickMode {
    fn from(mode: PickModeView) -> Self {
        match mode {
            PickModeView::Element => Self::Element,
            PickModeView::Region => Self::Region,
        }
    }
}

impl From<PickMode> for PickModeView {
    fn from(mode: PickMode) -> Self {
        match mode {
            PickMode::Element => Self::Element,
            PickMode::Region => Self::Region,
        }
    }
}
