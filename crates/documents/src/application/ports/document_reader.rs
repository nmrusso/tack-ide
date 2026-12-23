use std::path::Path;

use files::FileContentView;

use crate::domain::types::document_error::DocumentError;

/// Port: what a document shows, with the limits and the image detection of the Files module.
pub trait DocumentReader: Send + Sync {
    /// The content of the file at exactly the canonical `path`.
    ///
    /// # Errors
    ///
    /// `NotFound`, `NotAFile` (a link is never followed) or `Unreadable`.
    fn read(&self, path: &Path) -> Result<FileContentView, DocumentError>;
}
