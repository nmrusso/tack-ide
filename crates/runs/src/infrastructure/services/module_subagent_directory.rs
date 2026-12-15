use std::path::PathBuf;

use agents::wiring::AgentHandlers;
use agents::{AgentId, FindSessionAgentsQuery};
use sessions::SessionId;

use crate::application::ports::subagent_directory::SubagentDirectory;
use crate::domain::types::annotation_target::AnnotationTarget;

/// `SubagentDirectory` on the Agents module's contract (`FindSessionAgents`): a subagent's type
/// and description while the app knows it (this run).
pub(crate) struct ModuleSubagentDirectory {
    agents: AgentHandlers,
}

impl ModuleSubagentDirectory {
    pub(crate) fn new(agents: AgentHandlers) -> Self {
        Self { agents }
    }
}

impl SubagentDirectory for ModuleSubagentDirectory {
    fn target(
        &self,
        session_id: SessionId,
        agent_id: &AgentId,
        worktree: Option<PathBuf>,
    ) -> AnnotationTarget {
        let known = self
            .agents
            .find_session_agents
            .handle(FindSessionAgentsQuery { session_id })
            .into_iter()
            .find(|run| run.id == agent_id.as_str());
        AnnotationTarget::Subagent {
            agent_id: agent_id.clone(),
            agent_type: known.as_ref().and_then(|run| run.agent_type.clone()),
            description: known.and_then(|run| run.description),
            worktree,
        }
    }
}
