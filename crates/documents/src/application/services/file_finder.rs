use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::application::ports::document_files::DocumentFiles;
use crate::domain::services::path_text::spellings;
use crate::domain::services::{document_path, executable_files};
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_kind::DocumentKind;

/// Finds on disk the file a text names, and tells what it is.
#[derive(Clone)]
pub(crate) struct FileFinder {
    files: Arc<dyn DocumentFiles>,
}

impl FileFinder {
    pub(crate) fn new(files: Arc<dyn DocumentFiles>) -> Self {
        Self { files }
    }

    /// The document at `path` (one of `folders` when it is relative), resolved: `None` when
    /// nothing is there, it is no regular file or it is not a document.
    pub(crate) fn document(
        &self,
        path: &str,
        folders: &[PathBuf],
    ) -> Option<(PathBuf, DocumentKind)> {
        // Before the disk is asked: most of what a tool writes is source code.
        DocumentKind::of(Path::new(path))?;
        let path = self.first_file(path, folders).ok()?;
        let kind = DocumentKind::of(&path)?;
        Some((path, kind))
    }

    /// The file the user clicked and how it is shown.
    pub(crate) fn clicked(
        &self,
        text: &str,
        folders: &[PathBuf],
    ) -> Result<(PathBuf, DocumentKind), DocumentError> {
        let path = self.clicked_file(text, folders)?;
        let kind = DocumentKind::of(&path).unwrap_or_else(|| self.sniffed(&path));
        Ok((path, kind))
    }

    /// The file a click on `text` opens: any regular one, resolved, by the first of its
    /// spellings that is there. The file itself is not opened.
    pub(crate) fn clicked_file(
        &self,
        text: &str,
        folders: &[PathBuf],
    ) -> Result<PathBuf, DocumentError> {
        let spellings = spellings(text);
        if spellings
            .iter()
            .any(|spelling| document_path::is_network(spelling))
        {
            return Err(DocumentError::NetworkPath(text.to_owned()));
        }
        let mut refusal = DocumentError::InvalidPath(text.to_owned());
        for spelling in &spellings {
            match self.first_file(spelling, folders) {
                Ok(path) => return Ok(path),
                // A folder that is there says more than another spelling that is not.
                Err(error) if !matches!(refusal, DocumentError::NotAFile(_)) => refusal = error,
                Err(_) => {}
            }
        }
        Err(refusal)
    }

    fn first_file(&self, path: &str, folders: &[PathBuf]) -> Result<PathBuf, DocumentError> {
        let home = self.files.home();
        let mut refusal = if document_path::is_path(path) {
            DocumentError::NotFound(path.to_owned())
        } else {
            DocumentError::InvalidPath(path.to_owned())
        };
        for place in document_path::places(path, home.as_deref(), folders) {
            match self.resolved(&place) {
                Ok(path) => return Ok(path),
                Err(DocumentError::NotFound(_)) => {}
                Err(error) => refusal = error,
            }
        }
        Err(refusal)
    }

    /// The canonical path of the file at `place`: one of the user's on this machine, with a name
    /// the app can write down.
    fn resolved(&self, place: &Path) -> Result<PathBuf, DocumentError> {
        let shown = || place.display().to_string();
        if document_path::is_of_the_kernel(place) {
            return Err(DocumentError::NotAFile(shown()));
        }
        let path = self.files.resolve(place)?;
        let Some(text) = path.to_str() else {
            return Err(DocumentError::InvalidPath(shown()));
        };
        if document_path::is_network(text) {
            return Err(DocumentError::NetworkPath(shown()));
        }
        if document_path::is_of_the_kernel(&path) {
            return Err(DocumentError::NotAFile(shown()));
        }
        Ok(path)
    }

    /// How a file that is not a document by its extension is shown: as text when it starts like
    /// one.
    fn sniffed(&self, path: &Path) -> DocumentKind {
        let head = self
            .files
            .head(path, executable_files::HEAD)
            .unwrap_or_default();
        let is_text = !head.contains(&0)
            && std::str::from_utf8(&head).map_or_else(
                // Cut in the middle of a character is still text.
                |error| error.error_len().is_none(),
                |_| true,
            );
        if is_text {
            DocumentKind::Text
        } else {
            DocumentKind::System
        }
    }
}
