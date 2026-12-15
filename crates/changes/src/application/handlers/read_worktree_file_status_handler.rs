use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::worktree_file_status_view::WorktreeFileStatusView;
use crate::application::ports::git::Git;
use crate::application::queries::read_worktree_file_status_query::ReadWorktreeFileStatusQuery;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::worktree_file_status::WorktreeFileStatus;
use crate::domain::types::changes_error::ChangesError;

/// The git status of every file that is not clean in the worktree a folder is in (untracked,
/// renames and conflicts included, ignored left out), capped at
/// `WorktreeFileStatus::MAX_ENTRIES`.
///
/// Blocking (runs git): `Clone` for async entry points.
#[derive(Clone)]
pub struct ReadWorktreeFileStatusHandler {
    git: Arc<dyn Git>,
    roots: RootAllowList,
}

impl ReadWorktreeFileStatusHandler {
    pub(crate) fn new(git: Arc<dyn Git>, roots: RootAllowList) -> Self {
        Self { git, roots }
    }

    pub fn handle(
        &self,
        query: ReadWorktreeFileStatusQuery,
    ) -> Result<WorktreeFileStatusView, ChangesError> {
        let directory = known_directory(&query.root, &self.roots)?;
        let location = self.git.locate(&directory)?;
        let worktree = OpenedWorktree::of(directory, &location);
        let status = WorktreeFileStatus::new(self.git.file_statuses(&worktree)?);
        Ok(WorktreeFileStatusView::of(worktree.root(), &status))
    }
}
