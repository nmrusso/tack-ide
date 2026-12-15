use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::transcript_page_view::TranscriptPageView;
use crate::application::queries::read_agent_transcript_query::ReadAgentTranscriptQuery;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::wiring::AgentHandlers;

/// A page (up to 200 lines) of a subagent's transcript as readable entries: from `fromLine`, or
/// its last lines. Continue with `nextLine` (read again, or `watchAgentTranscript`).
#[tauri::command]
pub async fn read_agent_transcript(
    agents: State<'_, AgentHandlers>,
    query: ReadAgentTranscriptQuery,
) -> Result<TranscriptPageView, AgentCommandError> {
    let handler = agents.read_agent_transcript.clone();
    // Reading a transcript is file IO: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, AgentCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
