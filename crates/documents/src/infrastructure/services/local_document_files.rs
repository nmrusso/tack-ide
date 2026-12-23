use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use files::{FileSystem, FilesError};

use crate::application::ports::document_files::DocumentFiles;
use crate::domain::types::document_error::DocumentError;

/// `DocumentFiles` on the local disk. What is at a path is asked without opening it (a pipe or a
/// device would block or act); a file is opened through the Files module's `FileSystem`, which
/// opens regular files only.
pub(crate) struct LocalDocumentFiles {
    file_system: Arc<dyn FileSystem>,
    home: Option<PathBuf>,
}

impl LocalDocumentFiles {
    /// `~` is `home`.
    pub(crate) fn new(file_system: Arc<dyn FileSystem>, home: Option<PathBuf>) -> Self {
        Self { file_system, home }
    }
}

impl DocumentFiles for LocalDocumentFiles {
    fn home(&self) -> Option<PathBuf> {
        self.home.clone()
    }

    fn resolve(&self, path: &Path) -> Result<PathBuf, DocumentError> {
        let path = self
            .file_system
            .canonicalize(path)
            .map_err(|error| refused(path, error))?;
        ensure_regular(&path)?;
        Ok(path)
    }

    fn ensure_unmoved(&self, path: &Path) -> Result<(), DocumentError> {
        // The file itself first: `NotFound` for one that is gone, whatever its folders are.
        ensure_regular(path)?;
        let now = self
            .file_system
            .canonicalize(path)
            .map_err(|error| refused(path, error))?;
        if now == path {
            Ok(())
        } else {
            Err(DocumentError::NotAFile(path.display().to_string()))
        }
    }

    fn head(&self, path: &Path, max: u64) -> Result<Vec<u8>, DocumentError> {
        let folder = path
            .parent()
            .ok_or_else(|| DocumentError::NotAFile(path.display().to_string()))?;
        self.file_system
            .read_head(folder, path, max)
            .map_err(|error| refused(path, error))
    }
}

/// `path` itself is a regular file: not a link, a folder, a device, a pipe or a socket.
fn ensure_regular(path: &Path) -> Result<(), DocumentError> {
    let shown = || path.display().to_string();
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(()),
        Ok(_) => Err(DocumentError::NotAFile(shown())),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Err(DocumentError::NotFound(shown()))
        }
        Err(error) => Err(DocumentError::Unreadable {
            path: shown(),
            reason: error.to_string(),
        }),
    }
}

/// What the Files module answered about the file at `path`.
fn refused(path: &Path, error: FilesError) -> DocumentError {
    let path = path.display().to_string();
    match error {
        FilesError::NotFound(_) | FilesError::NotADirectory(_) => DocumentError::NotFound(path),
        FilesError::NotAFile(_) | FilesError::OutsideRoot(_) => DocumentError::NotAFile(path),
        error => DocumentError::Unreadable {
            path,
            reason: error.to_string(),
        },
    }
}
