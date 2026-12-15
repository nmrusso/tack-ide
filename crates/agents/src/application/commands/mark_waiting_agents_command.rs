use shared::SessionId;

use crate::domain::types::waiting_agent::WaitingAgent;

/// The subagents of a session whose requests wait for the user now: all of them, each once; none
/// when no request of a subagent waits. Sent by the Inbox module, which knows the requests and
/// when they are settled. Not exposed to the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkWaitingAgentsCommand {
    pub session_id: SessionId,
    pub waiting: Vec<WaitingAgent>,
}
