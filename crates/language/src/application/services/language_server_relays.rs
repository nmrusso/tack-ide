use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::application::services::language_server_relay::LanguageServerRelay;
use crate::domain::model::language_server::LanguageServerId;

/// The relay of every live server, by id.
#[derive(Default)]
pub(crate) struct LanguageServerRelays {
    relays: Mutex<HashMap<LanguageServerId, Arc<LanguageServerRelay>>>,
}

impl LanguageServerRelays {
    pub(crate) fn insert(&self, id: LanguageServerId, relay: Arc<LanguageServerRelay>) {
        self.relays().insert(id, relay);
    }

    pub(crate) fn get(&self, id: LanguageServerId) -> Option<Arc<LanguageServerRelay>> {
        self.relays().get(&id).cloned()
    }

    pub(crate) fn remove(&self, id: LanguageServerId) -> Option<Arc<LanguageServerRelay>> {
        self.relays().remove(&id)
    }

    fn relays(&self) -> MutexGuard<'_, HashMap<LanguageServerId, Arc<LanguageServerRelay>>> {
        // Every update is a single call: the map stays consistent after a panic.
        self.relays.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
