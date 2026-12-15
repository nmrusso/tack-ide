use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::unwatch_agent_transcript_command::UnwatchAgentTranscriptCommand;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::wiring::AgentHandlers;

/// Stops streaming a subagent's transcript; one not watched is ignored.
#[tauri::command]
pub fn unwatch_agent_transcript(
    agents: State<'_, AgentHandlers>,
    command: UnwatchAgentTranscriptCommand,
) -> Result<(), AgentCommandError> {
    agents
        .unwatch_agent_transcript
        .handle(command)
        .report_failure()
}
