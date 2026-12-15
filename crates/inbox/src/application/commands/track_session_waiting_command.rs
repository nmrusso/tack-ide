use shared::SessionId;

/// Session `session_id` now waits for the user (`waiting`) or no longer does. Not exposed to
/// the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackSessionWaitingCommand {
    pub session_id: SessionId,
    pub waiting: bool,
}
