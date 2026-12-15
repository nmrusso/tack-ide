use crate::domain::model::provider_session_id::ProviderSessionId;
use shared::SessionId;

/// A session learned the id its CLI gave the conversation it runs (Codex: its `notify`'s
/// `thread-id` or its rollout file; Claude: a new one after `/clear`), saved with it: from now
/// on it is resumed with that one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderSessionBound {
    pub session_id: SessionId,
    pub provider_session_id: ProviderSessionId,
}
