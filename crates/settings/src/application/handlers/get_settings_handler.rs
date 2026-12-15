use crate::application::mappers::app_settings_view::AppSettingsView;
use crate::application::queries::get_settings_query::GetSettingsQuery;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::domain::types::settings_error::SettingsError;

/// Every app setting (from memory once read: cheap enough for other modules to call on every
/// use). A section whose stored value cannot be used reads as its defaults; only a storage
/// that cannot be read fails.
#[derive(Clone)]
pub struct GetSettingsHandler {
    store: AppSettingsStore,
}

impl GetSettingsHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, _query: GetSettingsQuery) -> Result<AppSettingsView, SettingsError> {
        Ok(AppSettingsView::from(self.store.read()?.as_ref()))
    }
}
