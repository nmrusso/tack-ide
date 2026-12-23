use std::path::{Path, PathBuf};

use crate::domain::types::document_error::DocumentError;

/// Port: following the changes in a folder (`FilesChanged`, the Files module's).
pub trait FolderWatch: Send + Sync {
    /// Follows `folder` until it is let go (once per call); returns the canonical root its
    /// changes name.
    ///
    /// # Errors
    ///
    /// `WatchFailed` when it cannot be followed.
    fn hold(&self, folder: &Path) -> Result<PathBuf, DocumentError>;

    /// Follows `root` (what `hold` returned) no more.
    fn let_go(&self, root: &Path);

    /// The files directly in `folder`, inside `root`, but the ones its ignore rules match and
    /// the links.
    ///
    /// # Errors
    ///
    /// `WatchFailed` when it cannot be listed.
    fn files_in(&self, root: &Path, folder: &Path) -> Result<Vec<PathBuf>, DocumentError>;
}
