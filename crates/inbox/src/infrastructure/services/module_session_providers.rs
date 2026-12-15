use providers::ProviderKind;
use sessions::FindSessionProviderQuery;
use sessions::wiring::SessionHandlers;
use shared::SessionId;

use crate::application::ports::session_providers::SessionProviders;

/// `SessionProviders` on the Session module's contract: `FindSessionProvider` (a lookup by id).
pub(crate) struct ModuleSessionProviders {
    sessions: SessionHandlers,
}

impl ModuleSessionProviders {
    pub(crate) fn new(sessions: SessionHandlers) -> Self {
        Self { sessions }
    }
}

impl SessionProviders for ModuleSessionProviders {
    fn provider_of(&self, session_id: SessionId) -> Option<ProviderKind> {
        self.sessions
            .find_session_provider
            .handle(FindSessionProviderQuery { session_id })
    }
}
