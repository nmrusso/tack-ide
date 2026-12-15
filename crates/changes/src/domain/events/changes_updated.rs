use std::path::PathBuf;

use crate::domain::types::refresh_reason::RefreshReason;

/// What changed in a worktree may be different now: whoever shows it should read it again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangesUpdated {
    /// The worktree's root.
    pub root: PathBuf,
    /// The repository it belongs to (its common git dir): the overview of every worktree of the
    /// repo is stale too.
    pub repository: PathBuf,
    /// Why: who shows only part of them reads again for the reasons that can change it.
    pub reasons: Vec<RefreshReason>,
}
