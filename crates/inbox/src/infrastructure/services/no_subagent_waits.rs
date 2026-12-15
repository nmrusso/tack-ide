use shared::SessionId;

use crate::application::ports::subagent_waits::SubagentWaits;
use crate::domain::types::waiting_subagent::WaitingSubagent;

/// `SubagentWaits` without the Agents module: nobody is told (test default; feature
/// `test-support`, never in the app).
pub(crate) struct NoSubagentWaits;

impl SubagentWaits for NoSubagentWaits {
    fn set_waiting(&self, _session_id: SessionId, _waiting: Vec<WaitingSubagent>) {}
}
