use std::sync::Arc;

use shared::ReportCommandFailure;
use tauri::State;
use tauri::ipc::Channel;

use crate::application::commands::watch_agent_transcript_command::WatchAgentTranscriptCommand;
use crate::application::mappers::transcript_page_view::TranscriptPageView;
use crate::presentation::commands::agent_command_error::AgentCommandError;
use crate::presentation::gateways::channel_transcript_lines::ChannelTranscriptLines;
use crate::wiring::AgentHandlers;

/// Streams a subagent's transcript to `onLines` as it grows, from `fromLine` (absent: from its
/// current end), as pages of readable entries. Watching it again replaces the previous watch;
/// `unwatchAgentTranscript` stops it.
#[tauri::command]
pub async fn watch_agent_transcript(
    agents: State<'_, AgentHandlers>,
    command: WatchAgentTranscriptCommand,
    on_lines: Channel<TranscriptPageView>,
) -> Result<(), AgentCommandError> {
    let handler = agents.watch_agent_transcript.clone();
    let lines = Arc::new(ChannelTranscriptLines::new(on_lines));
    // Finding where to start reads the file: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, AgentCommandError>(handler.handle(command, lines)?))
        .await
        .report_failure()
}
