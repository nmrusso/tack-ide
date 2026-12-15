use serde::Serialize;

use crate::application::mappers::change_set_view::ChangeSetView;
use crate::application::mappers::worktree_view::WorktreeView;
use crate::domain::model::worktree_changes::WorktreeChanges;

/// A worktree with its changes; `changes` is `null` when it is not `available`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeChangesView {
    pub worktree: WorktreeView,
    pub changes: Option<ChangeSetView>,
}

impl From<&WorktreeChanges> for WorktreeChangesView {
    fn from(entry: &WorktreeChanges) -> Self {
        Self {
            worktree: WorktreeView::from(&entry.worktree),
            changes: entry.changes.as_ref().map(ChangeSetView::from),
        }
    }
}
