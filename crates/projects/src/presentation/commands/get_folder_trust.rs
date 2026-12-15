use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::folder_trust_view::FolderTrustView;
use crate::application::queries::get_folder_trust_query::GetFolderTrustQuery;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Whether the folder `path` (a project's root, a worktree, a session's folder) is trusted, and
/// the id of the project to trust for it (`null`: it is in no project, so it cannot be trusted).
#[tauri::command]
pub async fn get_folder_trust(
    projects: State<'_, ProjectHandlers>,
    query: GetFolderTrustQuery,
) -> Result<FolderTrustView, ProjectCommandError> {
    let handler = projects.get_folder_trust.clone();
    // It resolves paths and may run git: off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
