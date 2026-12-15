use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::provider_model_view::ProviderModelView;
use crate::application::queries::list_provider_models_query::ListProviderModelsQuery;
use crate::presentation::commands::provider_command_error::ProviderCommandError;
use crate::wiring::ProviderHandlers;

/// The models to offer for a provider (Claude: its documented aliases; Codex: the list it keeps
/// itself), in the order to show. May be empty: any model name can still be typed. Runs no CLI.
#[tauri::command]
pub async fn list_provider_models(
    providers: State<'_, ProviderHandlers>,
    query: ListProviderModelsQuery,
) -> Result<Vec<ProviderModelView>, ProviderCommandError> {
    let handler = providers.list_provider_models.clone();
    // Reads a file: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ProviderCommandError>(handler.handle(query)))
        .await
        .report_failure()
}
