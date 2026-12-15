use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::repository_overview_view::RepositoryOverviewView;
use crate::application::queries::list_worktree_changes_query::ListWorktreeChangesQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// The changes of every worktree of the repository `directory` is in, and the files changed in
/// two or more of them (at risk).
#[tauri::command]
pub async fn list_worktree_changes(
    changes: State<'_, ChangesHandlers>,
    query: ListWorktreeChangesQuery,
) -> Result<RepositoryOverviewView, ChangesCommandError> {
    let handler = changes.list_worktree_changes.clone();
    // Runs git for every worktree: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
