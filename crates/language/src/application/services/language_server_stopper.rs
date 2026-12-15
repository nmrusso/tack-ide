use std::sync::Arc;

use crate::application::ports::language_server_launcher::LanguageServerLauncher;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::language_error::LanguageError;
use crate::domain::types::lsp_lifecycle;

/// Stops servers politely: forgets them, mutes what they still say, sends `shutdown` and
/// `exit`, and leaves the process to the launcher. Callers hold the lifecycle lock.
pub(crate) struct LanguageServerStopper {
    repository: Arc<dyn LanguageServerRepository>,
    relays: Arc<LanguageServerRelays>,
    launcher: Arc<dyn LanguageServerLauncher>,
}

impl LanguageServerStopper {
    pub(crate) fn new(
        repository: Arc<dyn LanguageServerRepository>,
        relays: Arc<LanguageServerRelays>,
        launcher: Arc<dyn LanguageServerLauncher>,
    ) -> Self {
        Self {
            repository,
            relays,
            launcher,
        }
    }

    /// Stops one server; its process is ended in the background.
    pub(crate) fn stop(&self, id: LanguageServerId) -> Result<(), LanguageError> {
        self.ask_to_exit(id)?;
        self.launcher.stop(id);
        Ok(())
    }

    /// Stops every server and waits until their processes are gone. Returns how many.
    pub(crate) fn stop_all(&self) -> usize {
        for server in self.repository.all() {
            // Only fails for a server forgotten meanwhile; nothing to do then.
            self.ask_to_exit(server.id()).ok();
        }
        self.launcher.stop_all()
    }

    fn ask_to_exit(&self, id: LanguageServerId) -> Result<(), LanguageError> {
        let server = self
            .repository
            .remove(id)
            .ok_or_else(|| LanguageError::NotFound(id.to_string()))?;
        if let Some(relay) = self.relays.remove(id) {
            relay.stop_forwarding();
        }
        for message in [
            lsp_lifecycle::SHUTDOWN_REQUEST,
            lsp_lifecycle::EXIT_NOTIFICATION,
        ] {
            if let Err(error) = self.launcher.send(id, message) {
                tracing::debug!(server_id = %id, %error, "language server already gone");
            }
        }
        tracing::info!(server_id = %id, server = server.spec().name(), "language server stopping");
        Ok(())
    }
}
