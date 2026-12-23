use std::path::Path;

use crate::domain::types::document_error::DocumentError;

/// Port: the desktop, for one file. It gets none of the environment the app was packed with.
pub trait DocumentDesktop: Send + Sync {
    /// Opens the file with the system's program for it, without waiting for it. Whoever calls
    /// made sure that it would not run the file.
    ///
    /// # Errors
    ///
    /// `OpenFailed` when the system cannot be asked.
    fn open(&self, path: &Path) -> Result<(), DocumentError>;

    /// Shows the file in the system's file manager.
    ///
    /// # Errors
    ///
    /// `RevealFailed` when the file manager cannot be asked.
    fn reveal(&self, path: &Path) -> Result<(), DocumentError>;
}
