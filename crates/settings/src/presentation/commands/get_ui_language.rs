use shared::ReportCommandFailure;
use tauri::State;

use crate::application::mappers::ui_language_view::UiLanguageView;
use crate::application::queries::get_ui_language_query::GetUiLanguageQuery;
use crate::presentation::commands::settings_command_error::SettingsCommandError;
use crate::wiring::SettingsHandlers;

/// The UI language setting: `system` (follow the OS locale) until the user chooses one.
#[tauri::command]
pub async fn get_ui_language(
    settings: State<'_, SettingsHandlers>,
) -> Result<UiLanguageView, SettingsCommandError> {
    let handler = settings.get_ui_language.clone();
    // It reads the database: off the async workers.
    shared::run_blocking(move || {
        Ok::<_, SettingsCommandError>(handler.handle(GetUiLanguageQuery {})?)
    })
    .await
    .report_failure()
}
