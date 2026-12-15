use crate::application::commands::update_settings_command::UpdateSettingsCommand;
use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::application::validations::patched_settings::patched_settings;
use crate::domain::types::settings_error::SettingsError;

/// Changes the settings the command gives, all or nothing; returns every setting as saved.
#[derive(Clone)]
pub struct UpdateSettingsHandler {
    store: AppSettingsStore,
}

impl UpdateSettingsHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, command: UpdateSettingsCommand) -> Result<AppSettingsView, SettingsError> {
        let saved = self
            .store
            .update(|settings| patched_settings(settings, &command))?;
        tracing::info!("settings updated");
        Ok(AppSettingsView::from(saved.as_ref()))
    }
}
