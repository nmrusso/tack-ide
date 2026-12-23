use std::sync::Arc;

use crate::application::mappers::file_content_view::FileContentView;
use crate::application::ports::file_system::FileSystem;
use crate::application::queries::read_exact_file_query::ReadExactFileQuery;
use crate::application::services::file_content;
use crate::domain::types::files_error::FilesError;

/// Opens a file another module vouches for, with the limits and the image detection of `ReadFile`.
/// Read only: nothing writes a file outside a root. `NotAFile` when a link, a folder or a device
/// is there by now; no link in its folders is followed either.
///
/// Blocking (reads the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct ReadExactFileHandler {
    file_system: Arc<dyn FileSystem>,
}

impl ReadExactFileHandler {
    pub(crate) fn new(file_system: Arc<dyn FileSystem>) -> Self {
        Self { file_system }
    }

    pub fn handle(&self, query: &ReadExactFileQuery) -> Result<FileContentView, FilesError> {
        let shown = || query.path.display().to_string();
        let metadata = self
            .file_system
            .entry_metadata(&query.path)?
            .ok_or_else(|| FilesError::NotFound(shown()))?;
        if metadata.symlink || metadata.is_directory() {
            return Err(FilesError::NotAFile(shown()));
        }
        file_content::of(self.file_system.as_ref(), &query.path, metadata.size)
    }
}
