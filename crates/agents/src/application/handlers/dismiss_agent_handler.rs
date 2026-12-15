use crate::application::commands::dismiss_agent_command::DismissAgentCommand;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::validations::ids::{agent_id, session_id};
use crate::domain::types::agent_error::AgentError;

/// Clears an ended subagent from its session's lists (`AgentDismissed`): it is no longer listed
/// nor reported. A running one cannot be cleared; clearing one twice changes nothing.
#[derive(Clone)]
pub struct DismissAgentHandler {
    runs: AgentRuns,
}

impl DismissAgentHandler {
    pub(crate) fn new(runs: AgentRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: DismissAgentCommand) -> Result<(), AgentError> {
        let session_id = session_id(&command.session_id)?;
        let agent_id = agent_id(&command.agent_id)?;
        self.runs.dismiss(session_id, &agent_id)
    }
}
