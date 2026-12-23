use std::sync::Arc;

use crate::application::commands::reveal_document_command::RevealDocumentCommand;
use crate::application::ports::document_desktop::DocumentDesktop;
use crate::application::services::document_records::DocumentRecords;
use crate::application::validations::ids::session_id;
use crate::domain::types::document_error::DocumentError;

/// Shows a document of a session in the system's file manager. Refused as `ReadDocument` does.
///
/// Blocking (asks the disk and the file manager).
#[derive(Clone)]
pub struct RevealDocumentHandler {
    records: DocumentRecords,
    desktop: Arc<dyn DocumentDesktop>,
}

impl RevealDocumentHandler {
    pub(crate) fn new(records: DocumentRecords, desktop: Arc<dyn DocumentDesktop>) -> Self {
        Self { records, desktop }
    }

    pub fn handle(&self, command: &RevealDocumentCommand) -> Result<(), DocumentError> {
        let document = self
            .records
            .allowed(session_id(&command.session_id)?, &command.path)?;
        self.desktop.reveal(document.path())
    }
}
