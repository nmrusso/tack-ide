use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::commands::send_preview_annotations_command::SendPreviewAnnotationsCommand;
use crate::application::mappers::annotations_sent_view::AnnotationsSentView;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// Types annotations into a session's prompt (not submitted); a subagent's context goes to
/// its parent session, naming it.
#[tauri::command]
pub async fn send_preview_annotations(
    runs: State<'_, RunHandlers>,
    command: SendPreviewAnnotationsCommand,
) -> Result<AnnotationsSentView, RunCommandError> {
    let handler = runs.send_preview_annotations.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
