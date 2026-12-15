use shared::Timestamp;

/// A subagent with requests waiting for the user, and since when the oldest of them does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingSubagent {
    pub agent_id: String,
    pub since: Timestamp,
}
