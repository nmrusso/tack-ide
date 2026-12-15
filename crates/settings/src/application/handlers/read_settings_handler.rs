use std::sync::Arc;

use crate::application::queries::read_settings_query::ReadSettingsQuery;
use crate::application::services::app_settings_store::AppSettingsStore;
use crate::domain::model::app_settings::AppSettings;
use crate::domain::types::settings_error::SettingsError;

/// Every app setting, shared: the same `Arc` until a change is saved, so a read copies
/// nothing and other modules may read on every use. A section whose stored value cannot be
/// used reads as its defaults; only a storage that cannot be read fails.
#[derive(Clone)]
pub struct ReadSettingsHandler {
    store: AppSettingsStore,
}

impl ReadSettingsHandler {
    pub(crate) fn new(store: AppSettingsStore) -> Self {
        Self { store }
    }

    pub fn handle(&self, _query: ReadSettingsQuery) -> Result<Arc<AppSettings>, SettingsError> {
        self.store.read()
    }
}
