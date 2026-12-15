use crate::domain::model::project::ProjectId;
use crate::domain::types::project_worktree::ProjectWorktree;

/// The worktrees of a project's repository changed (one was added, removed, locked, or checked
/// out another branch, inside or outside the app): `worktrees` is the whole list now, the main
/// one first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectWorktreesChanged {
    pub project_id: ProjectId,
    pub worktrees: Vec<ProjectWorktree>,
}
