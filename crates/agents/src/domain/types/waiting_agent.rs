use shared::Timestamp;

use crate::domain::model::agent_id::AgentId;

/// A subagent whose request waits for the user's answer, and since when. Who knows the requests
/// (the Inbox module) tells; here nothing decides when one is settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaitingAgent {
    pub agent_id: AgentId,
    pub since: Timestamp,
}
