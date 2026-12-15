use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::worktree_comparison_view::WorktreeComparisonView;
use crate::application::queries::compare_worktrees_query::CompareWorktreesQuery;
use crate::presentation::commands::changes_command_error::ChangesCommandError;
use crate::wiring::ChangesHandlers;

/// Two worktrees of one repository compared, left to right: committed (`git diff` of their
/// heads) and uncommitted (their files on disk).
#[tauri::command]
pub async fn compare_worktrees(
    changes: State<'_, ChangesHandlers>,
    query: CompareWorktreesQuery,
) -> Result<WorktreeComparisonView, ChangesCommandError> {
    let handler = changes.compare_worktrees.clone();
    // Runs git and reads files: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ChangesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
