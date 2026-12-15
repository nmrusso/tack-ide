use agents::wiring::AgentHandlers;
use agents::{AgentId, MarkWaitingAgentsCommand, WaitingAgent};
use shared::SessionId;

use crate::application::ports::subagent_waits::SubagentWaits;
use crate::domain::types::waiting_subagent::WaitingSubagent;

/// `SubagentWaits` on the Agents module's contract: `MarkWaitingAgents` (in memory). An id the
/// Agents module takes for no subagent is left out.
pub(crate) struct ModuleSubagentWaits {
    agents: AgentHandlers,
}

impl ModuleSubagentWaits {
    pub(crate) fn new(agents: AgentHandlers) -> Self {
        Self { agents }
    }
}

impl SubagentWaits for ModuleSubagentWaits {
    fn set_waiting(&self, session_id: SessionId, waiting: Vec<WaitingSubagent>) {
        let waiting = waiting
            .into_iter()
            .filter_map(|subagent| {
                let agent_id = AgentId::parse(&subagent.agent_id)
                    .inspect_err(|error| tracing::debug!(%error, "waiting subagent ignored"))
                    .ok()?;
                Some(WaitingAgent {
                    agent_id,
                    since: subagent.since,
                })
            })
            .collect();
        self.agents
            .mark_waiting_agents
            .handle(MarkWaitingAgentsCommand {
                session_id,
                waiting,
            });
    }
}
