use agents::FindSessionAgentsQuery;
use agents::wiring::AgentHandlers;
use shared::SessionId;

use crate::application::ports::subagent_directory::SubagentDirectory;

/// `SubagentDirectory` on the Agents module's contract: the subagent's run among
/// `FindSessionAgents` (in memory), its description.
pub(crate) struct ModuleSubagentDirectory {
    agents: AgentHandlers,
}

impl ModuleSubagentDirectory {
    pub(crate) fn new(agents: AgentHandlers) -> Self {
        Self { agents }
    }
}

impl SubagentDirectory for ModuleSubagentDirectory {
    fn description(&self, session_id: SessionId, agent_id: &str) -> Option<String> {
        self.agents
            .find_session_agents
            .handle(FindSessionAgentsQuery { session_id })
            .into_iter()
            .find(|run| run.id == agent_id)?
            .description
    }
}
