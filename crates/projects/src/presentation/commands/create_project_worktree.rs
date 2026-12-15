use shared::ReportCommandFailure;
use tauri::State;

use crate::application::commands::create_project_worktree_command::CreateProjectWorktreeCommand;
use crate::application::mappers::project_worktree_view::ProjectWorktreeView;
use crate::presentation::commands::project_command_error::ProjectCommandError;
use crate::wiring::ProjectHandlers;

/// Creates `<root>/.claude/worktrees/<name>` on a new branch `name` from the root's `HEAD` and
/// returns it. Errors: `invalidInput` (bad name), `notAGitRepository`, `worktreeNameTaken`,
/// `worktreesFolderLinked` (nothing created), `worktreeOutsideProject` (created, and left there),
/// `git`.
#[tauri::command]
pub async fn create_project_worktree(
    projects: State<'_, ProjectHandlers>,
    command: CreateProjectWorktreeCommand,
) -> Result<ProjectWorktreeView, ProjectCommandError> {
    let handler = projects.create_project_worktree.clone();
    // It runs git (a checkout): off the async workers.
    shared::run_blocking(move || Ok::<_, ProjectCommandError>(handler.handle(command)?))
        .await
        .report_failure()
}
