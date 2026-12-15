use std::sync::Arc;

use shared::{OutputFlows, ReportCommandFailure, run_blocking};
use tauri::State;
use tauri::ipc::Channel;
use terminals::TerminalBytes;

use crate::application::commands::attach_run_output_command::AttachRunOutputCommand;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::presentation::gateways::channel_run_output::ChannelRunOutput;
use crate::wiring::RunHandlers;

/// Streams a run's terminal output (raw bytes) to `onOutput`: its recent output first, then
/// live, across restarts. A channel attached before gets nothing more.
#[tauri::command]
pub async fn attach_run_output(
    runs: State<'_, RunHandlers>,
    flows: State<'_, OutputFlows>,
    command: AttachRunOutputCommand,
    on_output: Channel<TerminalBytes>,
) -> Result<(), RunCommandError> {
    let handler = runs.attach_run_output.clone();
    let output = Arc::new(ChannelRunOutput::new(on_output, &flows));
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command, output)?))
        .await
        .report_failure()
}
