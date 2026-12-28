use std::path::PathBuf;
use std::sync::Arc;

use files::FileContentView;

use crate::application::ports::document_reader::DocumentReader;
use crate::application::ports::document_sessions::DocumentSessions;
use crate::application::queries::preview_printed_image_query::PreviewPrintedImageQuery;
use crate::application::services::file_finder::FileFinder;
use crate::application::validations::ids::session_id;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_kind::DocumentKind;

/// The picture, as a data URL, in the file a click on a printed path would open; `None` when
/// there is none to show. The mouse passes over paths without meaning to, so this records
/// nothing and gives no access, and **only a picture ever comes back**: the file is an image by
/// the name it resolves to, or it is not opened, and by its first bytes.
///
/// Blocking (reads the file).
#[derive(Clone)]
pub struct PreviewPrintedImageHandler {
    sessions: Arc<dyn DocumentSessions>,
    finder: FileFinder,
    reader: Arc<dyn DocumentReader>,
}

impl PreviewPrintedImageHandler {
    pub(crate) fn new(
        sessions: Arc<dyn DocumentSessions>,
        finder: FileFinder,
        reader: Arc<dyn DocumentReader>,
    ) -> Self {
        Self {
            sessions,
            finder,
            reader,
        }
    }

    pub fn handle(
        &self,
        query: &PreviewPrintedImageQuery,
    ) -> Result<Option<String>, DocumentError> {
        let id = session_id(&query.session_id)?;
        let session = self
            .sessions
            .find(id)
            .ok_or_else(|| DocumentError::SessionNotFound(id.to_string()))?;
        match self.picture(&query.path, &session.folders) {
            // Nobody asked for this file: a click says what is wrong with it.
            Err(
                DocumentError::InvalidPath(_)
                | DocumentError::NetworkPath(_)
                | DocumentError::NotFound(_)
                | DocumentError::NotAFile(_),
            ) => Ok(None),
            answer => answer,
        }
    }

    fn picture(&self, text: &str, folders: &[PathBuf]) -> Result<Option<String>, DocumentError> {
        let path = self.finder.clicked_file(text, folders)?;
        if !DocumentKind::of(&path).is_some_and(DocumentKind::is_image) {
            return Ok(None);
        }
        Ok(match self.reader.read(&path)? {
            FileContentView::Image { data } => Some(data),
            FileContentView::Text { .. }
            | FileContentView::Binary { .. }
            | FileContentView::TooLarge { .. } => None,
        })
    }
}
