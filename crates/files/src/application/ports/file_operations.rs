use std::path::Path;

use crate::domain::types::files_error::FilesError;

/// Port: changing the tree. Paths were already checked against the root; a symlink is acted on
/// itself, never on what it points to.
///
/// The folder of every path is canonical, and an operation acts in the very folder that was
/// checked: when a symlink has taken the place of one of its folders meanwhile, it fails instead
/// of following it.
pub trait FileOperations: Send + Sync {
    /// Creates an empty file.
    ///
    /// # Errors
    ///
    /// `AlreadyExists` when something is there; a `FilesError` for any other I/O failure.
    fn create_file(&self, path: &Path) -> Result<(), FilesError>;

    /// Creates a folder (its parent must exist).
    ///
    /// # Errors
    ///
    /// `AlreadyExists` when something is there; a `FilesError` for any other I/O failure.
    fn create_directory(&self, path: &Path) -> Result<(), FilesError>;

    /// Renames or moves `from` to `to`.
    ///
    /// # Errors
    ///
    /// `AlreadyExists` when `to` exists (it never replaces); a `FilesError` for any other I/O
    /// failure.
    fn rename(&self, from: &Path, to: &Path) -> Result<(), FilesError>;

    /// Copies `from` (a file, or a folder recursively) to the new path `to`. Symlinks are copied
    /// as symlinks.
    ///
    /// # Errors
    ///
    /// A `FilesError` when `to` exists or an I/O call fails.
    fn copy(&self, from: &Path, to: &Path) -> Result<(), FilesError>;

    /// Moves `path` (a file or a whole folder) to the system trash. Never deletes for good.
    ///
    /// # Errors
    ///
    /// A `FilesError` when the entry cannot be moved to the trash.
    fn trash(&self, path: &Path) -> Result<(), FilesError>;
}
