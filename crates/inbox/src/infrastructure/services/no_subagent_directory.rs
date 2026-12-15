use shared::SessionId;

use crate::application::ports::subagent_directory::SubagentDirectory;

/// `SubagentDirectory` without the Agents module: no description is known (test default;
/// feature `test-support`, never in the app).
pub(crate) struct NoSubagentDirectory;

impl SubagentDirectory for NoSubagentDirectory {
    fn description(&self, _session_id: SessionId, _agent_id: &str) -> Option<String> {
        None
    }
}
