use crate::domain::types::worktree_mode::WorktreeMode;

/// Port: what a project gets when it is opened for the first time (Settings → General). Read on
/// every first open, so a change applies to the next new project.
pub trait NewProjectDefaults: Send + Sync {
    fn worktree_mode(&self) -> WorktreeMode;
}
