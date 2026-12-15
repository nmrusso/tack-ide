use crate::application::commands::set_ui_language_command::SetUiLanguageCommand;
use crate::application::mappers::ui_language_view::UiLanguageView;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::domain::types::settings_error::SettingsError;
use crate::domain::types::ui_language::UiLanguage;

/// Saves the UI language setting; returns it as saved.
#[derive(Clone)]
pub struct SetUiLanguageHandler {
    store: AppSettingsStore,
}

impl SetUiLanguageHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, command: SetUiLanguageCommand) -> Result<UiLanguageView, SettingsError> {
        let language = UiLanguage::from(command.language);
        let saved = self.store.update(|mut settings| {
            settings.ui_language = language;
            Ok(settings)
        })?;
        tracing::info!(?language, "UI language set");
        Ok(saved.ui_language.into())
    }
}
