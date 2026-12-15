use std::fmt;

use providers::HookRequestId;
use shared::SessionId;

/// Identifies a pending request across the app: the request id of the hook that waits for it,
/// or `open-session-<session id>` for a session that waits in its terminal.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PendingRequestId(String);

impl PendingRequestId {
    pub fn of_hook(request: &HookRequestId) -> Self {
        Self(request.to_string())
    }

    pub fn of_waiting_session(session_id: SessionId) -> Self {
        Self(format!("open-session-{session_id}"))
    }

    /// The id as the UI sent it back (any text; an unknown one is simply not found).
    pub fn from_text(text: &str) -> Self {
        Self(text.to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PendingRequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
