use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::close_project_command::CloseProjectCommand;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Closes an open project; closing a closed one does nothing.
#[tauri::command]
pub async fn close_project(
    projects: State<'_, ProjectHandlers>,
    command: CloseProjectCommand,
) -> Result<(), ProjectCommandError> {
    let handler = projects.close_project.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
