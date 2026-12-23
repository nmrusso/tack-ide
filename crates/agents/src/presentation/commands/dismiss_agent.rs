use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::dismiss_agent_command::DismissAgentCommand;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::wiring::AgentHandlers;

/// Clears an ended, stalled or silent subagent from its session's lists; `agentsChanged` reports
/// it as `dismissed`. One that runs or waits for the user is rejected (`stillRunning`).
// Synchronous: it only touches memory.
#[tauri::command]
pub fn dismiss_agent(
    agents: State<'_, AgentHandlers>,
    command: DismissAgentCommand,
) -> Result<(), AgentCommandError> {
    agents.dismiss_agent.handle(command).report_failure()
}
