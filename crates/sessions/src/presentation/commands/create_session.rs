use shared::{OutputFlows, ReportCommandFailure};
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use terminals::TerminalBytes;

use crate::application::commands::create_session_command::CreateSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::presentation::gateways::channel_session_output::ChannelSessionOutput;
use crate::wiring::SessionHandlers;

/// Creates a session at the project's root and starts its CLI (Claude:
/// `claude --session-id <uuid> [--name <name>]`). Its terminal's raw output streams to
/// `onOutput`; changes arrive as `sessionChangedEvent`. A CLI that could not start comes back
/// with `status.state === "failed"`.
#[tauri::command]
pub async fn create_session(
    sessions: State<'_, SessionHandlers>,
    flows: State<'_, OutputFlows>,
    command: CreateSessionCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<SessionView, SessionCommandError> {
    let output = Arc::new(ChannelSessionOutput::new(on_output, &flows));
    let handler = sessions.create_session.clone();
    // Finding the binary, opening the PTY and fork/exec block: keep them off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command, output)?))
        .await
        .report_failure()
}
