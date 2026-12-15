use serde::{Deserialize, Serialize};

use crate::domain::types::assist_mode::AssistMode;

/// `"edit"` (change the code; the default in the UI) or `"ask"` (answer about it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AssistModeView {
    Edit,
    Ask,
}

impl From<AssistModeView> for AssistMode {
    fn from(mode: AssistModeView) -> Self {
        match mode {
            AssistModeView::Edit => Self::Edit,
            AssistModeView::Ask => Self::Ask,
        }
    }
}
