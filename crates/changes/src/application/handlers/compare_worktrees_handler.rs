use std::collections::BTreeSet;
use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::file_change_view::file_change_views;
use crate::application::mappers::worktree_comparison_view::WorktreeComparisonView;
use crate::application::mappers::worktree_view::WorktreeView;
use crate::application::ports::git::Git;
use crate::application::queries::compare_worktrees_query::CompareWorktreesQuery;
use crate::application::validations::absolute_directory::absolute_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::model::worktree::Worktree;
use crate::domain::types::changes_error::ChangesError;
use crate::domain::types::git_location::GitLocation;

/// Two worktrees of one repository compared, left to right: what their commits differ in
/// (`git diff <left head> <right head>`) and, for the files uncommitted in either, what differs
/// on disk.
///
/// Blocking (runs git, reads files): `Clone` for async entry points.
#[derive(Clone)]
pub struct CompareWorktreesHandler {
    git: Arc<dyn Git>,
    roots: RootAllowList,
}

impl CompareWorktreesHandler {
    pub(crate) fn new(git: Arc<dyn Git>, roots: RootAllowList) -> Self {
        Self { git, roots }
    }

    pub fn handle(
        &self,
        query: CompareWorktreesQuery,
    ) -> Result<WorktreeComparisonView, ChangesError> {
        let (left_directory, right_directory) = (
            absolute_directory(&query.left)?,
            absolute_directory(&query.right)?,
        );
        // Any worktree of a known folder's repository: the other one must share it (below).
        if !self.roots.allows(&left_directory) && !self.roots.allows(&right_directory) {
            return Err(ChangesError::UnknownRoot(query.left));
        }
        let left = self.git.locate(&left_directory)?;
        let right = self.git.locate(&right_directory)?;
        if left.repository != right.repository {
            return Err(ChangesError::WorktreeNotFound(query.right));
        }
        let worktrees = self.git.worktrees(&left.root)?;
        let left_worktree = find_worktree(&worktrees, &left, &query.left)?;
        let right_worktree = find_worktree(&worktrees, &right, &query.right)?;

        // Each is read with the other's trust too: they share the repository.
        let opened_left = OpenedWorktree::of(left_directory, &left);
        let opened_right = OpenedWorktree::of(right_directory, &right).read_with(&opened_left);
        let opened_left = opened_left.read_with(&opened_right);

        let committed = match (&left_worktree.head, &right_worktree.head) {
            (Some(from), Some(to)) => self.git.committed_changes(&opened_left, from, to)?,
            _ => Vec::new(),
        };
        let paths = self.uncommitted_paths(&opened_left, &opened_right)?;
        let uncommitted = self
            .git
            .compare_working_trees(&opened_left, &right.root, &paths)?;

        Ok(WorktreeComparisonView {
            left: WorktreeView::from(left_worktree),
            right: WorktreeView::from(right_worktree),
            committed: file_change_views(&committed),
            uncommitted: file_change_views(&uncommitted),
        })
    }

    /// Every path uncommitted in either worktree.
    fn uncommitted_paths(
        &self,
        left: &OpenedWorktree,
        right: &OpenedWorktree,
    ) -> Result<Vec<RepoPath>, ChangesError> {
        let mut paths = BTreeSet::new();
        for worktree in [left, right] {
            for change in self.git.uncommitted_changes(worktree)? {
                paths.extend(change.touched_paths().cloned());
            }
        }
        Ok(paths.into_iter().collect())
    }
}

fn find_worktree<'a>(
    worktrees: &'a [Worktree],
    location: &GitLocation,
    requested: &str,
) -> Result<&'a Worktree, ChangesError> {
    worktrees
        .iter()
        .find(|worktree| worktree.is_rooted_at(&location.root))
        .ok_or_else(|| ChangesError::WorktreeNotFound(requested.to_owned()))
}
