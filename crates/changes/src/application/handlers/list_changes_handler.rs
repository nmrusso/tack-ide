use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::change_set_view::ChangeSetView;
use crate::application::ports::git::Git;
use crate::application::queries::list_changes_query::ListChangesQuery;
use crate::application::services::change_set_reader::ChangeSetReader;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::types::changes_error::ChangesError;

/// What changed in the worktree a directory is in: uncommitted, and on the branch vs the
/// repository's base branch.
///
/// Blocking (runs git): async entry points run it on a blocking thread, which is why it is
/// `Clone`.
#[derive(Clone)]
pub struct ListChangesHandler {
    git: Arc<dyn Git>,
    change_sets: Arc<ChangeSetReader>,
    roots: RootAllowList,
}

impl ListChangesHandler {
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

    pub fn handle(&self, query: ListChangesQuery) -> Result<ChangeSetView, ChangesError> {
        let directory = known_directory(&query.directory, &self.roots)?;
        let location = self.git.locate(&directory)?;
        let base = self.change_sets.base_of(&location.repository);
        let changes = self
            .change_sets
            .read(&OpenedWorktree::of(directory, &location), &base)?;
        Ok(ChangeSetView::from(&changes))
    }
}
