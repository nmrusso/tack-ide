use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::line_hunk_view::LineHunkView;
use crate::application::ports::git::Git;
use crate::application::queries::read_file_line_changes_query::ReadFileLineChangesQuery;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::types::changes_error::ChangesError;

/// The lines of a file on disk that differ from `HEAD`, as hunks for the editor gutter (an
/// untracked file is all added).
///
/// Blocking (runs git, reads the file): `Clone` for async entry points.
#[derive(Clone)]
pub struct ReadFileLineChangesHandler {
    git: Arc<dyn Git>,
    roots: RootAllowList,
}

impl ReadFileLineChangesHandler {
    pub(crate) fn new(git: Arc<dyn Git>, roots: RootAllowList) -> Self {
        Self { git, roots }
    }

    pub fn handle(
        &self,
        query: ReadFileLineChangesQuery,
    ) -> Result<Vec<LineHunkView>, ChangesError> {
        let directory = known_directory(&query.root, &self.roots)?;
        let path = RepoPath::new(query.path)?;
        let location = self.git.locate(&directory)?;
        let worktree = OpenedWorktree::of(directory, &location);
        let hunks = self.git.line_changes(&worktree, &path)?;
        Ok(hunks.iter().map(LineHunkView::from).collect())
    }
}
