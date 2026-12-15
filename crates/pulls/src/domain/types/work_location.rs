use std::path::PathBuf;

use crate::domain::types::work_state::WorkState;

/// A folder some session or subagent works (or worked) in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkLocation {
    /// Any folder inside a worktree.
    pub folder: PathBuf,
    pub state: WorkState,
}

impl WorkLocation {
    pub fn active(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
            state: WorkState::Active,
        }
    }

    pub fn finished(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
            state: WorkState::Finished,
        }
    }
}
