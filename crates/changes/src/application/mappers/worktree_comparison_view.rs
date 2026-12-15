use serde::Serialize;

use crate::application::mappers::file_change_view::FileChangeView;
use crate::application::mappers::worktree_view::WorktreeView;

/// Two worktrees compared, from `left` to `right`.
///
/// To diff a file: committed is `left.head` vs `right.head` (both readable from either
/// worktree); on disk is the left worktree's file vs the right one's (`revision: null`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WorktreeComparisonView {
    pub left: WorktreeView,
    pub right: WorktreeView,
    /// `git diff <left head> <right head>`: what the two branches differ in, committed.
    pub committed: Vec<FileChangeView>,
    /// The files uncommitted in either worktree, compared on disk; equal ones left out.
    pub uncommitted: Vec<FileChangeView>,
}
