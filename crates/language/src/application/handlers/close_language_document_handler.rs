use std::sync::{Arc, Mutex, PoisonError};

use shared::Clock;

use crate::application::commands::close_language_document_command::CloseLanguageDocumentCommand;
use crate::domain::model::document_path::DocumentPath;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::language_error::LanguageError;

/// Unregisters a document the editor closed. When it was the server's last one, the server
/// stops after the grace period unless a document is opened again. Closing on a server that is
/// gone, or a document that is not open, does nothing.
pub struct CloseLanguageDocumentHandler {
    repository: Arc<dyn LanguageServerRepository>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
}

impl CloseLanguageDocumentHandler {
    pub(crate) fn new(
        repository: Arc<dyn LanguageServerRepository>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            clock,
            lifecycle,
        }
    }

    pub fn handle(&self, command: CloseLanguageDocumentCommand) -> Result<(), LanguageError> {
        let id = LanguageServerId::parse(&command.server_id)
            .map_err(|_| LanguageError::InvalidId(command.server_id.clone()))?;
        let document = DocumentPath::new(command.path)?;
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(mut server) = self.repository.get(id) {
            server.close_document(&document, self.clock.now());
            self.repository.save(server);
        }
        Ok(())
    }
}
