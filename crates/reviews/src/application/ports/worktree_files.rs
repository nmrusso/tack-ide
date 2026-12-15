use std::path::Path;

use changes::RepoPath;

use crate::domain::types::review_error::ReviewError;

/// Port: the files of a worktree as they are on disk now.
pub trait WorktreeFiles: Send + Sync {
    /// The text of `file` in the worktree at `worktree`; `None` when it is gone or is not text
    /// (binary, too large). Blocking.
    ///
    /// # Errors
    ///
    /// `FileUnreadable` when it cannot be told.
    fn current_text(&self, worktree: &Path, file: &RepoPath)
    -> Result<Option<String>, ReviewError>;
}
