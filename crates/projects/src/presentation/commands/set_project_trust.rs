use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::set_project_trust_command::SetProjectTrustCommand;
use crate::application::mappers::project_view::ProjectView;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Trusts a project's folder and its worktrees, or takes the trust back (the language servers
/// there that run workspace code stop); returns the project as it is now. A change is announced
/// as `project-trust-changed`. Errors: `invalidInput`, `notFound`, `storageReadOnly`, `storage`.
#[tauri::command]
pub async fn set_project_trust(
    projects: State<'_, ProjectHandlers>,
    command: SetProjectTrustCommand,
) -> Result<ProjectView, ProjectCommandError> {
    let handler = projects.set_project_trust.clone();
    // It takes the module's lock and writes the database: off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
