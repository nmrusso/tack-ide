use shared::{OutputFlows, ReportCommandFailure};
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use terminals::TerminalBytes;

use crate::application::commands::restart_session_command::RestartSessionCommand;
use crate::application::mappers::session_view::SessionView;
use crate::presentation::commands::session_command_error::SessionCommandError;
use crate::presentation::gateways::channel_session_output::ChannelSessionOutput;
use crate::wiring::SessionHandlers;

/// Starts a session's CLI again (a new CLI session) in a new terminal whose output streams to
/// `onOutput`; a running one is stopped first.
#[tauri::command]
pub async fn restart_session(
    sessions: State<'_, SessionHandlers>,
    flows: State<'_, OutputFlows>,
    command: RestartSessionCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<SessionView, SessionCommandError> {
    let output = Arc::new(ChannelSessionOutput::new(on_output, &flows));
    let handler = sessions.restart_session.clone();
    // Starting the CLI blocks: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, SessionCommandError>(handler.handle(command, output)?))
        .await
        .report_failure()
}
