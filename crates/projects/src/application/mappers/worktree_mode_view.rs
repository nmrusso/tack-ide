use serde::{Deserialize, Serialize};

use crate::domain::types::worktree_mode::WorktreeMode;

/// A project's worktree mode as the UI sees it: `off` (sessions start at the root), `create`
/// (every new session gets its own worktree) or `ask` (the New session dialog asks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WorktreeModeView {
    Off,
    Create,
    Ask,
}

impl From<WorktreeMode> for WorktreeModeView {
    fn from(mode: WorktreeMode) -> Self {
        match mode {
            WorktreeMode::Off => Self::Off,
            WorktreeMode::Create => Self::Create,
            WorktreeMode::Ask => Self::Ask,
        }
    }
}

impl From<WorktreeModeView> for WorktreeMode {
    fn from(mode: WorktreeModeView) -> Self {
        match mode {
            WorktreeModeView::Off => Self::Off,
            WorktreeModeView::Create => Self::Create,
            WorktreeModeView::Ask => Self::Ask,
        }
    }
}
