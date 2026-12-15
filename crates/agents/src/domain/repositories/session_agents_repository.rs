use shared::SessionId;

use crate::domain::model::session_agents::SessionAgents;

/// Port: where each session's subagents live (in memory: they only matter while the app runs).
pub(crate) trait SessionAgentsRepository: Send + Sync {
    fn get(&self, session_id: SessionId) -> Option<SessionAgents>;
    fn save(&self, agents: SessionAgents);
    fn all(&self) -> Vec<SessionAgents>;
    fn remove(&self, session_id: SessionId);
}
