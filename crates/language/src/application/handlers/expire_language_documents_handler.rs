use std::sync::{Arc, Mutex, PoisonError};

use shared::{Clock, Timestamp};

use crate::application::commands::expire_language_documents_command::ExpireLanguageDocumentsCommand;
use crate::application::services::language_server_settings::LanguageServerSettings;
use crate::domain::model::language_server::LanguageServer;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;

/// The editor (re)loaded and lost track of what it had open: every open document stays only
/// until the grace period ends unless the editor opens it again. Dropped documents count as
/// closed then.
pub struct ExpireLanguageDocumentsHandler {
    settings: LanguageServerSettings,
    repository: Arc<dyn LanguageServerRepository>,
    clock: Arc<dyn Clock>,
    lifecycle: Arc<Mutex<()>>,
}

impl ExpireLanguageDocumentsHandler {
    pub(crate) fn new(
        settings: LanguageServerSettings,
        repository: Arc<dyn LanguageServerRepository>,
        clock: Arc<dyn Clock>,
        lifecycle: Arc<Mutex<()>>,
    ) -> Self {
        Self {
            settings,
            repository,
            clock,
            lifecycle,
        }
    }

    /// Returns how many servers had documents to expire.
    pub fn handle(&self, _command: ExpireLanguageDocumentsCommand) -> usize {
        let grace =
            i64::try_from(self.settings.limits().stop_grace().as_millis()).unwrap_or(i64::MAX);
        let deadline = Timestamp::from_millis(self.clock.now().as_millis().saturating_add(grace));
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.repository
            .all()
            .into_iter()
            .filter(LanguageServer::has_open_documents)
            .map(|mut server| {
                server.expire_documents_at(deadline);
                self.repository.save(server);
            })
            .count()
    }
}
