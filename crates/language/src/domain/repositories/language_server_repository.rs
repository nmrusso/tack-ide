use crate::domain::model::language_server::{LanguageServer, LanguageServerId};
use crate::domain::model::server_key::ServerKey;

/// Port: the live language servers while the app runs (they are never persisted).
pub(crate) trait LanguageServerRepository: Send + Sync {
    fn save(&self, server: LanguageServer);
    fn get(&self, id: LanguageServerId) -> Option<LanguageServer>;
    fn find_by_key(&self, key: &ServerKey) -> Option<LanguageServer>;
    /// Every live server, oldest first.
    fn all(&self) -> Vec<LanguageServer>;
    fn remove(&self, id: LanguageServerId) -> Option<LanguageServer>;
}
