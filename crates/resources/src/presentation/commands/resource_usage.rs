use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::resource_usage_view::ResourceUsageView;
use crate::application::queries::resource_usage_query::ResourceUsageQuery;
use crate::presentation::commands::resources_command_error::ResourcesCommandError;
use crate::wiring::ResourceHandlers;

/// One full sample now (every session, terminal and the app), outside any watch.
#[tauri::command]
pub async fn resource_usage(
    resources: State<'_, ResourceHandlers>,
    query: ResourceUsageQuery,
) -> Result<ResourceUsageView, ResourcesCommandError> {
    let handler = resources.resource_usage.clone();
    // Reads `/proc`: keep it off the async workers. Reported here, as this command's failure.
    shared::run_blocking(move || Ok::<_, ResourcesCommandError>(handler.handle(query)?))
        .await
        .report_failure()
}
