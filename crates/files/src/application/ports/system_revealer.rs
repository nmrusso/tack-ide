use std::path::Path;

use crate::domain::types::files_error::FilesError;

/// Port: showing an entry in the desktop's file manager.
pub trait SystemRevealer: Send + Sync {
    /// Shows `path` in the desktop's file manager.
    ///
    /// # Errors
    ///
    /// `Reveal` when the file manager cannot be asked.
    fn reveal(&self, path: &Path) -> Result<(), FilesError>;
}
