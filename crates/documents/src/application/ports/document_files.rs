use std::path::{Path, PathBuf};

use crate::domain::types::document_error::DocumentError;

/// Port: what the disk says of a file. Blocking.
pub trait DocumentFiles: Send + Sync {
    /// The user's folder (`~`).
    fn home(&self) -> Option<PathBuf>;

    /// The canonical path of the regular file at `path`, every link followed.
    ///
    /// # Errors
    ///
    /// `NotFound` when nothing is there, `NotAFile` for a folder, a device or a pipe (never
    /// opened to find out).
    fn resolve(&self, path: &Path) -> Result<PathBuf, DocumentError>;

    /// The regular file resolved to `path` before is still at that very path: not gone, not a
    /// link now, itself or one of its folders.
    ///
    /// # Errors
    ///
    /// `NotFound` when nothing is there, `NotAFile` when something else is.
    fn ensure_unmoved(&self, path: &Path) -> Result<(), DocumentError>;

    /// The first `max` bytes at most of the file at the canonical `path`.
    ///
    /// # Errors
    ///
    /// `NotFound`, `NotAFile` or `Unreadable`.
    fn head(&self, path: &Path, max: u64) -> Result<Vec<u8>, DocumentError>;
}
