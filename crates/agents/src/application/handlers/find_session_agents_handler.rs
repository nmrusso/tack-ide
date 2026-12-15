use crate::application::mappers::agent_run_view::AgentRunView;
use crate::application::queries::find_session_agents_query::FindSessionAgentsQuery;
use crate::application::services::agent_runs::AgentRuns;

/// The subagents of a session, in the order they started, but the ones the user cleared (none
/// for a session without any).
#[derive(Clone)]
pub struct FindSessionAgentsHandler {
    runs: AgentRuns,
}

impl FindSessionAgentsHandler {
    pub(crate) fn new(runs: AgentRuns) -> Self {
        Self { runs }
    }

    pub fn handle(&self, query: FindSessionAgentsQuery) -> Vec<AgentRunView> {
        self.runs
            .runs_of(query.session_id)
            .iter()
            .map(AgentRunView::from)
            .collect()
    }
}
