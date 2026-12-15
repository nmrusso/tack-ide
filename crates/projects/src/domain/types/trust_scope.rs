use std::path::PathBuf;

use crate::domain::model::project::ProjectId;

/// What one project decides about folders: its root, its repository's worktrees and whether the
/// user trusts it. Paths are canonical.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustScope {
    pub project_id: ProjectId,
    pub root: PathBuf,
    pub worktrees: Vec<PathBuf>,
    pub trusted: bool,
}
