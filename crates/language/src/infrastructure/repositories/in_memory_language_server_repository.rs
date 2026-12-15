use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::domain::model::language_server::{LanguageServer, LanguageServerId};
use crate::domain::model::server_key::ServerKey;
use crate::domain::repositories::language_server_repository::LanguageServerRepository;

/// Live servers in memory: they only live as long as the app.
#[derive(Default)]
pub(crate) struct InMemoryLanguageServerRepository {
    servers: Mutex<HashMap<LanguageServerId, LanguageServer>>,
}

impl InMemoryLanguageServerRepository {
    fn servers(&self) -> MutexGuard<'_, HashMap<LanguageServerId, LanguageServer>> {
        // Every update is a single call: the map stays consistent after a panic.
        self.servers.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl LanguageServerRepository for InMemoryLanguageServerRepository {
    fn save(&self, server: LanguageServer) {
        self.servers().insert(server.id(), server);
    }

    fn get(&self, id: LanguageServerId) -> Option<LanguageServer> {
        self.servers().get(&id).cloned()
    }

    fn find_by_key(&self, key: &ServerKey) -> Option<LanguageServer> {
        self.servers()
            .values()
            .find(|server| server.key() == key)
            .cloned()
    }

    fn all(&self) -> Vec<LanguageServer> {
        let mut servers: Vec<LanguageServer> = self.servers().values().cloned().collect();
        // Ids are UUID v7: they sort by creation time.
        servers.sort_by_key(LanguageServer::id);
        servers
    }

    fn remove(&self, id: LanguageServerId) -> Option<LanguageServer> {
        self.servers().remove(&id)
    }
}
