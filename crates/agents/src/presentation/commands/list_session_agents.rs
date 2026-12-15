use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::agent_run_view::AgentRunView;
use crate::application::queries::find_session_agents_query::FindSessionAgentsQuery;
use crate::application::queries::list_session_agents_query::ListSessionAgentsQuery;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::wiring::AgentHandlers;

/// The subagents of a session, in the order they started; changes arrive as `agentsChanged`.
// Synchronous: it only touches memory.
#[tauri::command]
pub fn list_session_agents(
    agents: State<'_, AgentHandlers>,
    query: ListSessionAgentsQuery,
) -> Result<Vec<AgentRunView>, AgentCommandError> {
    FindSessionAgentsQuery::try_from(query)
        .map(|query| agents.find_session_agents.handle(query))
        .report_failure()
}
