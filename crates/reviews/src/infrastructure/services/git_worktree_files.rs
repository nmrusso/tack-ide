use std::path::Path;
use std::sync::Arc;

use changes::{FileContent, Git, RepoPath};

use crate::application::ports::worktree_files::WorktreeFiles;
use crate::domain::types::review_error::ReviewError;

/// `WorktreeFiles` on the Changes module's `Git` port: the file on disk in the worktree (never
/// outside it, symlinks included); binary and oversized files are not text.
pub(crate) struct GitWorktreeFiles {
    git: Arc<dyn Git>,
}

impl GitWorktreeFiles {
    pub(crate) fn new(git: Arc<dyn Git>) -> Self {
        Self { git }
    }
}

impl WorktreeFiles for GitWorktreeFiles {
    fn current_text(
        &self,
        worktree: &Path,
        file: &RepoPath,
    ) -> Result<Option<String>, ReviewError> {
        let unreadable =
            |error: changes::ChangesError| ReviewError::FileUnreadable(error.to_string());
        let root = self.git.locate(worktree).map_err(unreadable)?.root;
        Ok(
            match self
                .git
                .working_tree_file(&root, file)
                .map_err(unreadable)?
            {
                FileContent::Text(text) => Some(text),
                FileContent::Missing
                | FileContent::Binary { .. }
                | FileContent::TooLarge { .. } => None,
            },
        )
    }
}
