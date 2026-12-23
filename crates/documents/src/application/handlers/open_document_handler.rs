use std::sync::Arc;

use crate::application::commands::open_document_command::OpenDocumentCommand;
use crate::application::ports::document_desktop::DocumentDesktop;
use crate::application::ports::document_files::DocumentFiles;
use crate::application::services::document_records::DocumentRecords;
use crate::application::validations::ids::session_id;
use crate::domain::services::executable_files;
use crate::domain::types::document_error::DocumentError;
use crate::domain::types::document_kind::DocumentKind;

/// Opens a document of a session with the system's program for it. Refused as `ReadDocument`
/// does, and (`Executable`) unless its extension is a document's (`DocumentKind`) and it does not
/// start as a program does: the system could run it instead.
///
/// Blocking (asks the disk and starts a process).
#[derive(Clone)]
pub struct OpenDocumentHandler {
    records: DocumentRecords,
    files: Arc<dyn DocumentFiles>,
    desktop: Arc<dyn DocumentDesktop>,
}

impl OpenDocumentHandler {
    pub(crate) fn new(
        records: DocumentRecords,
        files: Arc<dyn DocumentFiles>,
        desktop: Arc<dyn DocumentDesktop>,
    ) -> Self {
        Self {
            records,
            files,
            desktop,
        }
    }

    pub fn handle(&self, command: &OpenDocumentCommand) -> Result<(), DocumentError> {
        let document = self
            .records
            .allowed(session_id(&command.session_id)?, &command.path)?;
        let path = document.path();
        if DocumentKind::of(path).is_none()
            || executable_files::starts_like_a_program(
                &self.files.head(path, executable_files::HEAD)?,
            )
        {
            return Err(DocumentError::Executable(command.path.clone()));
        }
        self.desktop.open(path)
    }
}
