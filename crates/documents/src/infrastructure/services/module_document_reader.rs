use std::path::Path;

use files::wiring::FileHandlers;
use files::{FileContentView, FilesError, ReadExactFileQuery};

use crate::application::ports::document_reader::DocumentReader;
use crate::domain::types::document_error::DocumentError;

/// `DocumentReader` on the Files module's contract (`ReadExactFile`).
pub(crate) struct ModuleDocumentReader {
    files: FileHandlers,
}

impl ModuleDocumentReader {
    pub(crate) fn new(files: FileHandlers) -> Self {
        Self { files }
    }
}

impl DocumentReader for ModuleDocumentReader {
    fn read(&self, path: &Path) -> Result<FileContentView, DocumentError> {
        self.files
            .read_exact_file
            .handle(&ReadExactFileQuery {
                path: path.to_path_buf(),
            })
            .map_err(|error| {
                let path = path.display().to_string();
                match error {
                    FilesError::NotFound(_) => DocumentError::NotFound(path),
                    FilesError::NotAFile(_) => DocumentError::NotAFile(path),
                    error => DocumentError::Unreadable {
                        path,
                        reason: error.to_string(),
                    },
                }
            })
    }
}
