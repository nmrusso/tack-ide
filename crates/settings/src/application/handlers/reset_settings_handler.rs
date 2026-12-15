use crate::application::commands::reset_settings_command::ResetSettingsCommand;
use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::domain::types::settings_error::SettingsError;
use crate::domain::types::settings_section::SettingsSection;

/// Puts one Settings page back to its defaults; returns every setting as saved.
#[derive(Clone)]
pub struct ResetSettingsHandler {
    store: AppSettingsStore,
}

impl ResetSettingsHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, command: ResetSettingsCommand) -> Result<AppSettingsView, SettingsError> {
        let section = SettingsSection::from(command.section);
        let saved = self.store.update(|mut settings| {
            settings.reset(section);
            Ok(settings)
        })?;
        tracing::info!(?section, "settings reset");
        Ok(AppSettingsView::from(saved.as_ref()))
    }
}
