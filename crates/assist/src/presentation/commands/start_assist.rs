use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::start_assist_command::StartAssistCommand;
use crate::application::mappers::assist_started_view::AssistStartedView;
use crate::presentation::commands::assist_command_error::AssistCommandError;
use crate::wiring::AssistHandlers;

/// Asks the code assistant to change or explain code; returns `{ requestId }` at once. Its
/// progress (`text`, `tool`) and its end (`done` with the replacement or the Markdown, or
/// `error`) arrive as `assistProgress` events carrying that id — listen before calling.
#[tauri::command]
pub async fn start_assist(
    assist: State<'_, AssistHandlers>,
    command: StartAssistCommand,
) -> Result<AssistStartedView, AssistCommandError> {
    let handler = assist.start_assist.clone();
    // Reads the mentioned files and spawns the CLI: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, AssistCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
