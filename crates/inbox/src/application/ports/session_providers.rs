use providers::ProviderKind;
use shared::SessionId;

/// Port: which CLI an open session runs; `None` for a session that is not open.
pub trait SessionProviders: Send + Sync {
    fn provider_of(&self, session_id: SessionId) -> Option<ProviderKind>;
}
