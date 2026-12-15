use shared::SessionId;

/// Drop the pending requests of session `session_id` (it closed, or its CLI no longer
/// runs); their hooks are released.
/// Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgetSessionRequestsCommand {
    pub session_id: SessionId,
}
