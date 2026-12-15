use std::sync::Arc;

use shared::{OutputFlows, ReportCommandFailure, run_blocking};
use tauri::State;
use tauri::ipc::Channel;
use terminals::TerminalBytes;

use crate::application::commands::attach_session_output_command::AttachSessionOutputCommand;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::presentation::gateways::channel_session_output::ChannelSessionOutput;
use crate::wiring::SessionHandlers;

/// Streams a running session's terminal output to `onOutput`, for a page that did not start it
/// (it was reloaded): its recent output first, then live. A channel that had it before gets
/// nothing more.
#[tauri::command]
pub async fn attach_session_output(
    sessions: State<'_, SessionHandlers>,
    flows: State<'_, OutputFlows>,
    command: AttachSessionOutputCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<(), SessionCommandError> {
    let output = Arc::new(ChannelSessionOutput::new(on_output, &flows));
    let handler = sessions.attach_session_output.clone();
    run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command, output)?))
        .await
        .report_failure()
}
