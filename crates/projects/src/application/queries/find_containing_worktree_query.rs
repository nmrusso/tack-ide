use std::path::PathBuf;

use crate::domain::model::project::ProjectId;

/// Which worktree of a project the work on `paths` (in the order it touched them) happened in:
/// the one containing the most recent of them that is in one. For other modules that attribute
/// an agent's tool calls to a worktree. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindContainingWorktreeQuery {
    pub project_id: ProjectId,
    pub paths: Vec<PathBuf>,
}
