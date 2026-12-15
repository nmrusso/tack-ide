use crate::domain::model::project::ProjectId;
use crate::domain::types::project_worktree::ProjectWorktree;

/// Port: the last listing of each project's worktrees (what other modules match paths against
/// without asking git on every tool call). Not persisted.
pub(crate) trait ProjectWorktreesRepository: Send + Sync {
    fn get(&self, project_id: ProjectId) -> Option<Vec<ProjectWorktree>>;
    fn save(&self, project_id: ProjectId, worktrees: Vec<ProjectWorktree>);
    fn remove(&self, project_id: ProjectId);
}
