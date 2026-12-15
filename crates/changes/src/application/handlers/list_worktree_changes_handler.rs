use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::repository_overview_view::RepositoryOverviewView;
use crate::application::ports::git::Git;
use crate::application::queries::list_worktree_changes_query::ListWorktreeChangesQuery;
use crate::application::services::change_set_reader::ChangeSetReader;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repository_overview::RepositoryOverview;
use crate::domain::model::worktree_changes::WorktreeChanges;
use crate::domain::types::changes_error::ChangesError;

/// The changes of every worktree of a repository against its base branch, and the files changed
/// in two or more of them (at risk). Worktrees without a checkout (bare, deleted folder) are
/// listed without changes; so is one in a project of its own that the user does not trust, when
/// reading it needs that trust (the folder opened has it already, so nothing would help it).
///
/// Blocking (runs git per worktree): `Clone` for async entry points.
#[derive(Clone)]
pub struct ListWorktreeChangesHandler {
    git: Arc<dyn Git>,
    change_sets: Arc<ChangeSetReader>,
    roots: RootAllowList,
}

impl ListWorktreeChangesHandler {
    pub(crate) fn new(
        git: Arc<dyn Git>,
        change_sets: Arc<ChangeSetReader>,
        roots: RootAllowList,
    ) -> Self {
        Self {
            git,
            change_sets,
            roots,
        }
    }

    pub fn handle(
        &self,
        query: ListWorktreeChangesQuery,
    ) -> Result<RepositoryOverviewView, ChangesError> {
        let directory = known_directory(&query.directory, &self.roots)?;
        let location = self.git.locate(&directory)?;
        let base = self.change_sets.base_of(&location.repository);
        let opened = OpenedWorktree::of(directory, &location);
        let mut worktrees = Vec::new();
        for worktree in self.git.worktrees(&location.root)? {
            let changes = if worktree.has_checkout() {
                match self
                    .change_sets
                    .read(&opened.sibling(&worktree.root), &base)
                {
                    Err(error @ ChangesError::WorktreeNotTrusted(_)) => {
                        tracing::warn!(%error, "a worktree is listed without its changes");
                        None
                    }
                    read => Some(read?),
                }
            } else {
                None
            };
            worktrees.push(WorktreeChanges { worktree, changes });
        }
        let overview = RepositoryOverview {
            repository: location.repository,
            base,
            worktrees,
        };
        Ok(RepositoryOverviewView::from(&overview))
    }
}
