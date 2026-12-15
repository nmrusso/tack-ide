use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::application::queries::list_project_worktrees_query::ListProjectWorktreesQuery;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// The worktrees of a project's repository, listed by git now: the main one first, each with
/// its branch; none for a folder outside git. Later changes arrive as
/// `project-worktrees-changed`.
#[tauri::command]
pub async fn list_project_worktrees(
    projects: State<'_, ProjectHandlers>,
    query: ListProjectWorktreesQuery,
) -> Result<Vec<ProjectWorktreeView>, ProjectCommandError> {
    let handler = projects.list_project_worktrees.clone();
    // It runs git: off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
