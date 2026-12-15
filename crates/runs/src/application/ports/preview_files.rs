use std::path::{Path, PathBuf};

use crate::domain::types::run_error::RunError;

/// Port: the app's files of previews, under its data folder.
pub trait PreviewFiles: Send + Sync {
    /// The browser profile (cookies, storage, cache) of previews of `worktree`: one per
    /// worktree; a shared one for previews of no worktree.
    fn profile_dir(&self, worktree: Option<&Path>) -> PathBuf;

    /// Saves a snapshot; its absolute path.
    ///
    /// # Errors
    ///
    /// `Files` when the snapshot cannot be written.
    fn save_snapshot(&self, png: &[u8]) -> Result<PathBuf, RunError>;

    /// The bytes of a snapshot this app saved.
    ///
    /// # Errors
    ///
    /// `NotASnapshot` for any other path; `Files` when it cannot be read.
    fn read_snapshot(&self, path: &Path) -> Result<Vec<u8>, RunError>;

    /// Whether `path` is a snapshot this app saved.
    fn is_snapshot(&self, path: &Path) -> bool;
}
