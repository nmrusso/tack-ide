use crate::domain::model::worktree_name_template::WorktreeNameTemplate;
use crate::domain::types::worktree_mode::WorktreeMode;

/// A project's worktree settings: whether new sessions get a worktree and how it is named.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeSettings {
    pub mode: WorktreeMode,
    pub name_template: WorktreeNameTemplate,
}
