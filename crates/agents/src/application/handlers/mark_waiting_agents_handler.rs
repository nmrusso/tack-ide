use crate::application::commands::mark_waiting_agents_command::MarkWaitingAgentsCommand;
use crate::application::services::agent_runs::AgentRuns;

/// The subagents of a session that wait for the user now: publishes `AgentWaiting` for the ones
/// that start to wait (a subagent not heard of yet, as soon as it is) and `AgentUpdated` for the
/// ones that no longer do, whose time counts from now.
#[derive(Clone)]
pub struct MarkWaitingAgentsHandler {
    runs: AgentRuns,
}

impl MarkWaitingAgentsHandler {
    pub(crate) fn new(runs: AgentRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, command: MarkWaitingAgentsCommand) {
        self.runs.set_waiting(command.session_id, command.waiting);
    }
}
