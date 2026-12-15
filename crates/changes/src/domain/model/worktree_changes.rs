use crate::domain::model::change_set::ChangeSet;
use crate::domain::model::worktree::Worktree;

/// A worktree with its changes; `None` when it has no checkout to read them from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeChanges {
    pub worktree: Worktree,
    pub changes: Option<ChangeSet>,
}
