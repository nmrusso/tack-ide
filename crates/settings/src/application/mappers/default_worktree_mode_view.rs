use serde::{Deserialize, Serialize};

use crate::domain::types::default_worktree_mode::DefaultWorktreeMode;

/// The worktree mode of new projects for the UI: `"off"`, `"create"` or `"ask"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum DefaultWorktreeModeView {
    Off,
    Create,
    Ask,
}

impl From<DefaultWorktreeMode> for DefaultWorktreeModeView {
    fn from(mode: DefaultWorktreeMode) -> Self {
        match mode {
            DefaultWorktreeMode::Off => Self::Off,
            DefaultWorktreeMode::Create => Self::Create,
            DefaultWorktreeMode::Ask => Self::Ask,
        }
    }
}

impl From<DefaultWorktreeModeView> for DefaultWorktreeMode {
    fn from(mode: DefaultWorktreeModeView) -> Self {
        match mode {
            DefaultWorktreeModeView::Off => Self::Off,
            DefaultWorktreeModeView::Create => Self::Create,
            DefaultWorktreeModeView::Ask => Self::Ask,
        }
    }
}

impl DefaultWorktreeModeView {
    /// The Project module's name of the mode (`off`, `create`, `ask`).
    pub fn as_str(self) -> &'static str {
        DefaultWorktreeMode::from(self).as_str()
    }
}
