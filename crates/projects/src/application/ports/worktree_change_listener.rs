use crate::domain::model::project::ProjectId;

/// Port: told when the worktrees of a watched project may have changed.
pub trait WorktreeChangeListener: Send + Sync {
    fn worktrees_may_have_changed(&self, project_id: ProjectId);
}
