use serde::Serialize;

use crate::application::mappers::file_change_view::{FileChangeView, file_change_views};
use crate::domain::model::change_set::ChangeSet;

/// What changed in one worktree, in the two groups the Changes tab shows.
///
/// To diff a file: uncommitted is `head` (left) vs the working tree (`revision: null`, right);
/// on the branch is `mergeBase` (left) vs `head` (right). A renamed file reads its
/// `previousPath` on the left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSetView {
    /// The worktree's root folder.
    pub root: String,
    /// The branch checked out; `null` when detached.
    pub branch: Option<String>,
    /// The commit checked out; `null` before the first commit.
    pub head: Option<String>,
    /// The base branch "on the branch" compares against.
    pub base: String,
    /// Where the branch left the base; `null` when the base was not found (then `onBranch` is
    /// empty).
    pub merge_base: Option<String>,
    /// The working tree vs `HEAD`, untracked files included.
    pub uncommitted: Vec<FileChangeView>,
    /// `HEAD` vs its merge-base with the base branch.
    pub on_branch: Vec<FileChangeView>,
}

impl From<&ChangeSet> for ChangeSetView {
    fn from(set: &ChangeSet) -> Self {
        Self {
            root: set.root().display().to_string(),
            branch: set.branch.clone(),
            head: set.head.clone(),
            base: set.base.to_string(),
            merge_base: set.merge_base.clone(),
            uncommitted: file_change_views(&set.uncommitted),
            on_branch: file_change_views(&set.on_branch),
        }
    }
}
