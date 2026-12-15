use shared::{OutputFlows, ReportCommandFailure};
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use terminals::TerminalBytes;

use crate::application::commands::restore_session_command::RestoreSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::presentation::gateways::channel_session_output::ChannelSessionOutput;
use crate::wiring::SessionHandlers;

/// Restores one session the previous run left open (one call per session, each with its own
/// output channel): its project is opened again if needed and its CLI session is resumed
/// (Claude: `claude --resume <uuid> [--name <name>]`; Codex: `codex resume <id>`) in a new
/// terminal whose output streams to `onOutput`. A CLI that could not start comes back with
/// `status.state === "failed"`; a session that cannot be restored is rejected with
/// `kind: "notRestorable"`.
#[tauri::command]
pub async fn restore_session(
    sessions: State<'_, SessionHandlers>,
    flows: State<'_, OutputFlows>,
    command: RestoreSessionCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<SessionView, SessionCommandError> {
    let output = Arc::new(ChannelSessionOutput::new(on_output, &flows));
    let handler = sessions.restore_session.clone();
    // Opening the project and starting the CLI block: keep them off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command, output)?))
        .await
        .report_failure()
}
