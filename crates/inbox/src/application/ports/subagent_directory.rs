use shared::SessionId;

/// Port: what a session's subagent was asked to do (the description of the `Agent` call that
/// launched it), when known.
pub trait SubagentDirectory: Send + Sync {
    fn description(&self, session_id: SessionId, agent_id: &str) -> Option<String>;
}
