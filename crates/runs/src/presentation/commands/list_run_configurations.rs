use shared::{ReportCommandFailure, run_blocking};
use tauri::State;

use crate::application::mappers::run_configuration_view::RunConfigurationView;
use crate::application::queries::list_run_configurations_query::ListRunConfigurationsQuery;
use crate::presentation::commands::run_command_error::RunCommandError;
use crate::wiring::RunHandlers;

/// The run configurations of a project as a worktree has them: detected in its files (or the
/// saved change of one), then the user's own.
#[tauri::command]
pub async fn list_run_configurations(
    runs: State<'_, RunHandlers>,
    query: ListRunConfigurationsQuery,
) -> Result<Vec<RunConfigurationView>, RunCommandError> {
    let handler = runs.list_run_configurations.clone();
    run_blocking(move || Ok::<_, RunCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
