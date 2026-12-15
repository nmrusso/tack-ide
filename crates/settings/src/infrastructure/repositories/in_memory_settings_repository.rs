use std::collections::HashMap;
use std::sync::Mutex;

use shared::MutexExt;

use crate::domain::model::stored_setting::StoredSetting;
use crate::domain::repositories::settings_repository::SettingsRepository;
use crate::domain::types::settings_error::SettingsError;

/// Settings in memory (the application tests use it; the app uses `SqliteSettingsRepository`).
#[derive(Default)]
pub(crate) struct InMemorySettingsRepository {
    settings: Mutex<HashMap<String, StoredSetting>>,
}

impl SettingsRepository for InMemorySettingsRepository {
    fn get(&self, key: &str) -> Result<Option<StoredSetting>, SettingsError> {
        Ok(self.settings.lock_unpoisoned().get(key).cloned())
    }

    fn save(&self, setting: &StoredSetting) -> Result<(), SettingsError> {
        self.settings
            .lock_unpoisoned()
            .insert(setting.key.clone(), setting.clone());
        Ok(())
    }

    fn save_all(&self, settings: &[StoredSetting]) -> Result<(), SettingsError> {
        self.settings.lock_unpoisoned().extend(
            settings
                .iter()
                .map(|setting| (setting.key.clone(), setting.clone())),
        );
        Ok(())
    }
}
