use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::task_lists_view::TaskListsView;
use crate::application::queries::read_task_lists_query::ReadTaskListsQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The tasks of several files of one place's `tasks` artifacts.
#[tauri::command]
pub async fn read_task_lists(
    workflows: State<'_, WorkflowHandlers>,
    query: ReadTaskListsQuery,
) -> Result<TaskListsView, WorkflowCommandError> {
    let handler = workflows.read_task_lists.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
