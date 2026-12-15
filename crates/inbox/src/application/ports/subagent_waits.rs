use shared::SessionId;

use crate::domain::types::waiting_subagent::WaitingSubagent;

/// Port: who follows the subagents is told which ones wait for the user.
pub trait SubagentWaits: Send + Sync {
    /// The subagents of `session_id` that wait for the user now are `waiting` (all of them). Told
    /// on every change of the session's requests, in order, while they are locked: it must not
    /// ask the inbox anything.
    fn set_waiting(&self, session_id: SessionId, waiting: Vec<WaitingSubagent>);
}
