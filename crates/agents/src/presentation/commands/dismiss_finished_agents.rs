use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::dismiss_finished_agents_command::DismissFinishedAgentsCommand;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::wiring::AgentHandlers;

/// Clears every ended subagent of a session from its lists (running ones stay); returns the ids
/// it cleared, each also reported by `agentsChanged` as `dismissed`.
// Synchronous: it only touches memory.
#[tauri::command]
pub fn dismiss_finished_agents(
    agents: State<'_, AgentHandlers>,
    command: DismissFinishedAgentsCommand,
) -> Result<Vec<String>, AgentCommandError> {
    agents
        .dismiss_finished_agents
        .handle(command)
        .report_failure()
}
