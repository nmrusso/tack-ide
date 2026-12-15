use shared::SessionId;

use crate::domain::types::request_kind::RequestKind;

/// Port: a system notification about a subagent's request, unless the user is looking at its
/// session. It never fails the caller.
pub trait SubagentAttention: Send + Sync {
    /// Subagent `label` (what the user knows it by, when known) of `session_id` asks for `kind`.
    fn ask(&self, session_id: SessionId, label: Option<&str>, kind: RequestKind);
}
