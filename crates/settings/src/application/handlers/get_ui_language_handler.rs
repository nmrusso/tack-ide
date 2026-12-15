use crate::application::mappers::ui_language_view::UiLanguageView;
use crate::application::queries::get_ui_language_query::GetUiLanguageQuery;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::domain::types::settings_error::SettingsError;

/// The UI language setting (upgraded on read). `system` when it was never set or its stored
/// value cannot be used (unknown language, saved by a newer app); only a storage that cannot be
/// read fails.
#[derive(Clone)]
pub struct GetUiLanguageHandler {
    store: AppSettingsStore,
}

impl GetUiLanguageHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, _query: GetUiLanguageQuery) -> Result<UiLanguageView, SettingsError> {
        Ok(self.store.read()?.ui_language.into())
    }
}
