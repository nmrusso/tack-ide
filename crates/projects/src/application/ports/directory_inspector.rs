use std::path::{Path, PathBuf};

use crate::domain::types::project_error::ProjectError;

/// Port: what the filesystem says about the folders of a project.
pub trait DirectoryInspector: Send + Sync {
    /// The canonical form of `path` (absolute, symlinks and `..` resolved).
    ///
    /// # Errors
    ///
    /// `PathNotFound` when nothing is there, `NotADirectory` when it is not a folder and
    /// `Inaccessible` when it cannot be read.
    fn canonical_directory(&self, path: &Path) -> Result<PathBuf, ProjectError>;

    /// Whether `path` itself is a symbolic link, also one to nothing (its last component is not
    /// followed); `false` when nothing is there.
    ///
    /// # Errors
    ///
    /// `Inaccessible` when that cannot be told.
    fn is_link(&self, path: &Path) -> Result<bool, ProjectError>;
}
