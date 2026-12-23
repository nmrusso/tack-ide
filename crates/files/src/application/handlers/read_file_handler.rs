use std::sync::Arc;

use crate::application::mappers::file_content_view::FileContentView;
use crate::application::ports::file_system::FileSystem;
use crate::application::queries::read_file_query::ReadFileQuery;
use crate::application::services::file_content;
use crate::application::services::path_guard::PathGuard;
use crate::domain::types::files_error::FilesError;

/// Opens a file for the editor: its text and `FileVersion`, or a notice when it is binary or
/// too large (a too-large file is not even read).
///
/// Blocking (reads the filesystem): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct ReadFileHandler {
    guard: Arc<PathGuard>,
    file_system: Arc<dyn FileSystem>,
}

impl ReadFileHandler {
    pub(crate) fn new(guard: Arc<PathGuard>, file_system: Arc<dyn FileSystem>) -> Self {
        Self { guard, file_system }
    }

    pub fn handle(&self, query: ReadFileQuery) -> Result<FileContentView, FilesError> {
        let root = self.guard.root(&query.root)?;
        let file = self.guard.existing_file(&root, &query.path)?;
        file_content::of(self.file_system.as_ref(), &file.path, file.metadata.size)
    }
}
