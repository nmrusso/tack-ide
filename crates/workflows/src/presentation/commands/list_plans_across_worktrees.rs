use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::plans_index_view::PlansIndexView;
use crate::application::queries::list_plans_across_worktrees_query::ListPlansAcrossWorktreesQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The plans index: every plan in the repository and its worktrees, with progress.
#[tauri::command]
pub async fn list_plans_across_worktrees(
    workflows: State<'_, WorkflowHandlers>,
    query: ListPlansAcrossWorktreesQuery,
) -> Result<PlansIndexView, WorkflowCommandError> {
    let handler = workflows.list_plans_across_worktrees.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
