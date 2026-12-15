use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::provider_view::ProviderView;
use crate::application::queries::list_providers_query::ListProvidersQuery;
use crate::presentation::commands::provider_command_error::ProviderCommandError;
use crate::wiring::ProviderHandlers;

/// Every provider (Claude, Codex) with its binary path and version; one that is not installed,
/// or does not answer `--version` in time, comes back with `available: false`.
#[tauri::command]
pub async fn list_providers(
    providers: State<'_, ProviderHandlers>,
) -> Result<Vec<ProviderView>, ProviderCommandError> {
    let handler = providers.list_providers.clone();
    // `--version` starts processes and waits for them: keep it off the async workers.
    shared::run_blocking(move || Ok::<_, ProviderCommandError>(handler.handle(ListProvidersQuery)))
        .await
        .report_failure()
}
