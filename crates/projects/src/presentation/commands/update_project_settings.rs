use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::update_project_settings_command::UpdateProjectSettingsCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Changes a project's worktree mode and name template; returns the project as it is now.
/// Errors: `invalidInput` (a template with an unknown placeholder or unsafe text), `notFound`,
/// `notAGitRepository` (`create` or `ask` for a folder outside git; `off` is always accepted),
/// `storageReadOnly`, `storage`.
#[tauri::command]
pub async fn update_project_settings(
    projects: State<'_, ProjectHandlers>,
    command: UpdateProjectSettingsCommand,
) -> Result<ProjectView, ProjectCommandError> {
    let handler = projects.update_project_settings.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
