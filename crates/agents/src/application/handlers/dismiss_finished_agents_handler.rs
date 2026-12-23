use crate::application::commands::dismiss_finished_agents_command::DismissFinishedAgentsCommand;
use crate::application::services::agent_runs::AgentRuns;
use crate::application::validations::ids::session_id;
use crate::domain::types::agent_error::AgentError;

/// Clears every ended subagent of a session from its lists (`AgentDismissed` each); the ones
/// that did not end stay, stalled and silent ones too. Returns the ids it cleared (none for a session without subagents).
#[derive(Clone)]
pub struct DismissFinishedAgentsHandler {
    runs: AgentRuns,
}

impl DismissFinishedAgentsHandler {
    pub(crate) fn new(runs: AgentRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: DismissFinishedAgentsCommand) -> Result<Vec<String>, AgentError> {
        let session_id = session_id(&command.session_id)?;
        Ok(self
            .runs
            .dismiss_finished(session_id)
            .iter()
            .map(ToString::to_string)
            .collect())
    }
}
