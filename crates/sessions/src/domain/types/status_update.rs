use crate::domain::events::session_attention_requested::SessionAttentionRequested;
use crate::domain::events::session_status_changed::SessionStatusChanged;

/// A session's status changed, and whether that change asks for the user's attention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusUpdate {
    pub changed: SessionStatusChanged,
    pub attention: Option<SessionAttentionRequested>,
}
