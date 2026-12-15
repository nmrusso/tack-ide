use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::cancel_assist_command::CancelAssistCommand;
use crate::presentation::commands::assist_command_error::AssistCommandError;
use crate::wiring::AssistHandlers;

/// Stops a running request: it ends with a `cancelled` error event. A request that already
/// ended is left alone.
#[tauri::command]
pub fn cancel_assist(
    assist: State<'_, AssistHandlers>,
    command: CancelAssistCommand,
) -> Result<(), AssistCommandError> {
    assist.cancel_assist.handle(command).report_failure()
}
