use std::sync::Arc;

use shared::RootAllowList;

use crate::application::mappers::revision_content_view::RevisionContentView;
use crate::application::ports::git::Git;
use crate::application::queries::read_file_at_revision_query::ReadFileAtRevisionQuery;
use crate::application::validations::known_directory::known_directory;
use crate::domain::model::opened_worktree::OpenedWorktree;
use crate::domain::model::repo_path::RepoPath;
use crate::domain::model::revision::Revision;
use crate::domain::types::changes_error::ChangesError;

/// One side of a file diff: the file at a revision, or on disk in the worktree. Binary and
/// oversized files come back without content.
///
/// Blocking (runs git, reads files): `Clone` for async entry points.
#[derive(Clone)]
pub struct ReadFileAtRevisionHandler {
    git: Arc<dyn Git>,
    roots: RootAllowList,
}

impl ReadFileAtRevisionHandler {
    pub(crate) fn new(git: Arc<dyn Git>, roots: RootAllowList) -> Self {
        Self { git, roots }
    }

    pub fn handle(
        &self,
        query: ReadFileAtRevisionQuery,
    ) -> Result<RevisionContentView, ChangesError> {
        let directory = known_directory(&query.directory, &self.roots)?;
        let path = RepoPath::new(query.path)?;
        let revision = query.revision.map(Revision::new).transpose()?;
        let location = self.git.locate(&directory)?;
        let worktree = OpenedWorktree::of(directory, &location);
        let content = match revision {
            None => self.git.working_tree_file(worktree.root(), &path)?,
            Some(revision) => {
                let commit = self
                    .git
                    .resolve_commit(&worktree, &revision)?
                    .ok_or_else(|| ChangesError::RevisionNotFound(revision.to_string()))?;
                self.git.file_at_commit(&worktree, &commit, &path)?
            }
        };
        Ok(RevisionContentView::from(content))
    }
}
