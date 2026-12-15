use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::open_project_command::OpenProjectCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Opens a folder as a project, or returns the project already rooted there.
#[tauri::command]
pub async fn open_project(
    projects: State<'_, ProjectHandlers>,
    command: OpenProjectCommand,
) -> Result<ProjectView, ProjectCommandError> {
    let handler = projects.open_project.clone();
    // Resolving the path touches the filesystem (it may be a slow mount): keep it off the async
    // workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
