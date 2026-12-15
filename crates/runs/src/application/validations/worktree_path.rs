use std::path::PathBuf;

use shared::AbsolutePath;

use crate::domain::types::run_error::RunError;

/// An absolute folder path without `..` (the worktree a run runs in or a preview belongs to),
/// normalized by the kernel's `AbsolutePath` so every spelling of a worktree keys the same.
pub(crate) fn worktree_path(text: &str) -> Result<PathBuf, RunError> {
    AbsolutePath::parse(text)
        .map(AbsolutePath::into_path_buf)
        .map_err(|_| RunError::InvalidWorktree(text.to_owned()))
}
