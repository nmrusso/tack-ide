use shared::SessionId;

/// A session was closed: drop its subagents and stop following their transcripts. Not exposed
/// to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgetSessionAgentsCommand {
    pub session_id: SessionId,
}
