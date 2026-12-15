use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::task_progress_view::TaskProgressView;
use crate::application::queries::read_plan_progress_query::ReadPlanProgressQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The progress of the plan of a session's location (`null`: no task list there).
#[tauri::command]
pub async fn read_plan_progress(
    workflows: State<'_, WorkflowHandlers>,
    query: ReadPlanProgressQuery,
) -> Result<Option<TaskProgressView>, WorkflowCommandError> {
    let handler = workflows.read_plan_progress.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
