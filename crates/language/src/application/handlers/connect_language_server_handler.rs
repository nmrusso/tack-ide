use std::sync::{Arc, Mutex, PoisonError};

use shared::Clock;

use crate::application::commands::connect_language_server_command::ConnectLanguageServerCommand;
use crate::application::ports::language_client::LanguageClient;
use crate::application::services::language_server_relays::LanguageServerRelays;
use crate::domain::model::language_server::LanguageServerId;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;
use crate::domain::types::language_error::LanguageError;

/// Connects the editor's client to a running server: from now on its messages and its exit go
/// there (a previous client gets nothing more). What the server said before any client
/// connected is dropped.
pub struct ConnectLanguageServerHandler {
    repository: Arc<dyn LanguageServerRepository>,
    relays: Arc<LanguageServerRelays>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
}

impl ConnectLanguageServerHandler {
    pub(crate) fn new(
        repository: Arc<dyn LanguageServerRepository>,
        relays: Arc<LanguageServerRelays>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            repository,
            relays,
            clock,
            lifecycle,
        }
    }

    pub fn handle(
        &self,
        command: ConnectLanguageServerCommand,
        client: Arc<dyn LanguageClient>,
    ) -> Result<(), LanguageError> {
        let id = LanguageServerId::parse(&command.server_id)
            .map_err(|_| LanguageError::InvalidId(command.server_id.clone()))?;
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let not_running = || LanguageError::NotRunning(id.to_string());
        let mut server = self.repository.get(id).ok_or_else(not_running)?;
        let relay = self.relays.get(id).ok_or_else(not_running)?;
        server.touch(self.clock.now());
        self.repository.save(server);
        relay.attach(client);
        Ok(())
    }
}
