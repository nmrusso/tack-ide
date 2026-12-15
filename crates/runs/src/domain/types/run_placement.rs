use std::path::PathBuf;

use shared::Timestamp;

use crate::domain::types::run_owner::RunOwner;

/// Where, for whom, on which port and when a run (re)starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunPlacement {
    pub worktree: PathBuf,
    pub owner: RunOwner,
    pub port: Option<u16>,
    pub at: Timestamp,
}
