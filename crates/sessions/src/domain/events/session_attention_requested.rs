use crate::domain::types::attention_reason::AttentionReason;
use shared::SessionId;

/// A session's agent asked for the user's attention: it waits for them, or it finished a long
/// turn. Published right after the `SessionStatusChanged` that caused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionAttentionRequested {
    pub session_id: SessionId,
    pub reason: AttentionReason,
}
