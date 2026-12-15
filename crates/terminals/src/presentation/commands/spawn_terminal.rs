use shared::{OutputFlows, ReportCommandFailure};
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;

use crate::application::commands::spawn_terminal_command::SpawnTerminalCommand;
use crate::application::commands::start_terminal_command::StartTerminalCommand;
use crate::application::mappers::terminal_view::TerminalView;
use crate::presentation::commands::terminal_bytes::TerminalBytes;
use crate::presentation::commands::terminal_command_error::TerminalCommandError;
use crate::presentation::gateways::channel_terminal_output::ChannelTerminalOutput;
use crate::wiring::TerminalHandlers;

/// Starts the user's shell in a PTY for a session. Its raw output (bytes) streams to `onOutput`;
/// what the page took is said with
/// `acknowledge_output`, and its exit arrives as the `terminalExitedEvent` event.
#[tauri::command]
pub async fn spawn_terminal(
    terminals: State<'_, TerminalHandlers>,
    flows: State<'_, OutputFlows>,
    command: SpawnTerminalCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<TerminalView, TerminalCommandError> {
    let output = Arc::new(ChannelTerminalOutput::new(on_output, &flows));
    let handler = terminals.start_terminal.clone();
    // Opening the PTY and fork/exec block: keep them off the async workers.
    shared::run_blocking(move || {
        let command = StartTerminalCommand::try_from(command)?;
        Ok::<_, TerminalCommandError>(handler.handle(command, output)?)
    })
    .await
    .report_failure()
}
