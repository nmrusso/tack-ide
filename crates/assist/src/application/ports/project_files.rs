use std::path::{Path, PathBuf};

use crate::domain::types::assist_error::AssistError;

/// Port: the files of the project a request runs in. Nothing outside the root is ever read:
/// paths are resolved by the filesystem (`..` and symlinks) before they are compared with it.
pub trait ProjectFiles: Send + Sync {
    /// The canonical form of the absolute folder `root`.
    ///
    /// # Errors
    ///
    /// `NotFound` when `root` is not a folder.
    fn canonical_root(&self, root: &Path) -> Result<PathBuf, AssistError>;

    /// The existing file `path` (absolute, or relative to the canonical `root`), as a path relative
    /// to `root`.
    ///
    /// # Errors
    ///
    /// `OutsideRoot` when the file resolves outside `root`, `NotFound` when it is missing or a
    /// folder.
    fn file_in_root(&self, root: &Path, path: &str) -> Result<String, AssistError>;

    /// The text of the file `path` inside `root` (like `file_in_root`).
    ///
    /// # Errors
    ///
    /// As `file_in_root`, and `UnusableMention` when the file is binary or larger than `max_bytes`.
    fn read_text(&self, root: &Path, path: &str, max_bytes: u64) -> Result<String, AssistError>;
}
