use shared::SessionId;

use crate::domain::model::pending_request_id::PendingRequestId;

/// Tell the user that a subagent's request waits for them (a system notification). Not exposed to
/// the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotifySubagentRequestCommand {
    pub session_id: SessionId,
    pub request_id: PendingRequestId,
}
