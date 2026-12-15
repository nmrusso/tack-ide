use serde::Serialize;

use crate::application::mappers::file_change_view::{FileChangeView, file_change_views};
use crate::domain::model::pushed_changes::PushedChanges;

/// What a pushed branch changes against its base, from the remote-tracking refs: never the working
/// tree nor commits not pushed yet.
///
/// To diff a file: `mergeBase` (left) vs `head` (right).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PushedChangesView {
    /// The root of the worktree they were read from.
    pub root: String,
    /// The last pushed commit this repository knows; `null` when it never pushed nor fetched the
    /// branch.
    pub head: Option<String>,
    /// Where the branch left its base; `null` when either of them is not here or its
    /// files were not asked for (then `files` is empty).
    pub merge_base: Option<String>,
    pub files: Vec<FileChangeView>,
    /// The host has commits this repository did not fetch: `files` are of an older push.
    pub is_outdated: bool,
    /// Commits of the local branch that were not pushed.
    pub not_pushed: u32,
    /// Pushed commits (that this repository knows) the local branch lacks.
    pub not_here: u32,
}

impl From<&PushedChanges> for PushedChangesView {
    fn from(changes: &PushedChanges) -> Self {
        Self {
            root: changes.root.display().to_string(),
            head: changes.head.clone(),
            merge_base: changes.merge_base.clone(),
            files: file_change_views(&changes.files),
            is_outdated: changes.is_outdated,
            not_pushed: changes.apart.only_left,
            not_here: changes.apart.only_right,
        }
    }
}
