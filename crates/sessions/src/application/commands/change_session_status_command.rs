use shared::SessionId;

use crate::domain::types::session_status::SessionStatus;

/// A status reported for a session (its terminal exited; later, provider hooks). Not exposed
/// to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeSessionStatusCommand {
    pub session_id: SessionId,
    pub status: SessionStatus,
    /// The terminal the report comes from, when it does: reports from a terminal that is not
    /// the session's current one are ignored.
    pub terminal_id: Option<String>,
}
