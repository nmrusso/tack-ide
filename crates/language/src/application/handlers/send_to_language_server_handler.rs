use std::sync::{Arc, Mutex, PoisonError};

use shared::Clock;

use crate::application::commands::send_to_language_server_command::SendToLanguageServerCommand;
use crate::application::ports::language_server_launcher::LanguageServerLauncher;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::language_error::LanguageError;

/// Passes one message from the editor to its server (unchanged; only a repeated `initialize`
/// is answered by the bridge) and counts it as a use of the server.
///
/// Only queues: it does not wait for the server.
pub struct SendToLanguageServerHandler {
    repository: Arc<dyn LanguageServerRepository>,
    relays: Arc<LanguageServerRelays>,
    launcher: Arc<dyn LanguageServerLauncher>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
}

impl SendToLanguageServerHandler {
    pub(crate) fn new(
        repository: Arc<dyn LanguageServerRepository>,
        relays: Arc<LanguageServerRelays>,
        launcher: Arc<dyn LanguageServerLauncher>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            relays,
            launcher,
            clock,
            lifecycle,
        }
    }

    pub fn handle(&self, command: SendToLanguageServerCommand) -> Result<(), LanguageError> {
        let id = LanguageServerId::parse(&command.server_id)
            .map_err(|_| LanguageError::InvalidId(command.server_id.clone()))?;
        let relay = {
            // Under the lock, so a server stopped or exited meanwhile is not saved back.
            let _lifecycle = self
                .lifecycle
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let not_running = || LanguageError::NotRunning(id.to_string());
            let mut server = self.repository.get(id).ok_or_else(not_running)?;
            let relay = self.relays.get(id).ok_or_else(not_running)?;
            server.touch(self.clock.now());
            self.repository.save(server);
            relay
        };
        if relay.passes_to_server(&command.message) {
            self.launcher.send(id, &command.message)?;
        }
        Ok(())
    }
}
