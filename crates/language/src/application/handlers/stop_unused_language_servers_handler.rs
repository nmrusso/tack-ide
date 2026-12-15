use std::sync::{Arc, Mutex, PoisonError};

use shared::Clock;

use crate::application::commands::stop_unused_language_servers_command::StopUnusedLanguageServersCommand;
use crate::application::services::language_server_settings::LanguageServerSettings;
use crate::application::services::language_server_stopper::LanguageServerStopper;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;

/// Drops the documents a reloaded editor did not open again in time, then stops every server
/// that has had no open document for the grace period. A server with open documents never
/// stops here. Run periodically by a job; `Clone` so the job can own it.
#[derive(Clone)]
pub struct StopUnusedLanguageServersHandler {
    settings: LanguageServerSettings,
    repository: Arc<dyn LanguageServerRepository>,
    stopper: Arc<LanguageServerStopper>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
}

impl StopUnusedLanguageServersHandler {
    pub(crate) fn new(
        settings: LanguageServerSettings,
        repository: Arc<dyn LanguageServerRepository>,
        stopper: Arc<LanguageServerStopper>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            settings,
            repository,
            stopper,
            clock,
            lifecycle,
        }
    }

    /// Returns how many servers it stopped.
    pub fn handle(&self, _command: StopUnusedLanguageServersCommand) -> usize {
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let now = self.clock.now();
        let grace = self.settings.limits().stop_grace();
        let mut stopped = 0;
        for mut server in self.repository.all() {
            server.release_expired_documents(now);
            if server.is_unused_for(now, grace) {
                tracing::info!(server_id = %server.id(), "stopping a language server without open documents");
                stopped += usize::from(self.stopper.stop(server.id()).is_ok());
            } else {
                self.repository.save(server);
            }
        }
        stopped
    }
}
