use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::session_workflow_view::SessionWorkflowView;
use crate::application::queries::resolve_session_workflow_query::ResolveSessionWorkflowQuery;
use crate::presentation::commands::workflow_command_error::WorkflowCommandError;
use crate::wiring::WorkflowHandlers;

/// The workflow of a session's location: its profile (`null` without one), branch and ticket.
#[tauri::command]
pub async fn resolve_session_workflow(
    workflows: State<'_, WorkflowHandlers>,
    query: ResolveSessionWorkflowQuery,
) -> Result<SessionWorkflowView, WorkflowCommandError> {
    let handler = workflows.resolve_session_workflow.clone();
    run_blocking(move || Ok::<_, WorkflowCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
