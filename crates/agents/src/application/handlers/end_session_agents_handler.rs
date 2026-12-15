use crate::application::commands::end_session_agents_command::EndSessionAgentsCommand;
use crate::application::services::agent_runs::AgentRuns;

/// Fails a session's running subagents (`session ended`) and drops its pending launches, now
/// that its CLI is gone: publishes `AgentFinished` for each. Hooks its old CLI fired before
/// this are stale from now on. Returns how many it ended.
#[derive(Clone)]
pub struct EndSessionAgentsHandler {
    runs: AgentRuns,
}

impl EndSessionAgentsHandler {
    pub(crate) fn new(runs: AgentRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: EndSessionAgentsCommand) -> usize {
        let session_id = command.session_id;
        let ended = self.runs.end_session(session_id);
        if ended > 0 {
            tracing::info!(%session_id, ended, "subagents of a stopped session ended");
        }
        ended
    }
}
