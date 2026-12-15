use shared::SessionId;

/// End the running subagents of a session whose CLI stopped (it exited, failed, was
/// interrupted, or restarts as a new CLI). Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndSessionAgentsCommand {
    pub session_id: SessionId,
}
