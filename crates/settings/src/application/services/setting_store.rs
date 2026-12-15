use std::sync::Arc;

use serde_json::Value;

use crate::domain::model::setting_definition::SettingDefinition;
use crate::domain::model::stored_setting::StoredSetting;
use crate::domain::repositories::settings_repository::SettingsRepository;
use crate::domain::types::settings_error::SettingsError;

/// Reads and writes settings by their definition (TECHNICAL.md §6.1): a value saved in an older
/// shape is upgraded when it is read (`SettingDefinition::upgrade`, the domain's rule) and
/// written back in the current one, so each upgrade runs once.
#[derive(Clone)]
pub(crate) struct SettingStore {
    repository: Arc<dyn SettingsRepository>,
}

impl SettingStore {
    pub(crate) fn new(repository: Arc<dyn SettingsRepository>) -> Self {
        Self { repository }
    }

    /// The value of `definition`'s setting in its current shape; `None` when it was never
    /// saved. A write-back that fails (a read-only database) is logged: the upgraded value is
    /// still returned.
    pub(crate) fn read(
        &self,
        definition: &SettingDefinition,
    ) -> Result<Option<Value>, SettingsError> {
        let Some(stored) = self.repository.get(definition.key())? else {
            return Ok(None);
        };
        if definition.is_current(&stored) {
            return Ok(Some(stored.value));
        }
        let from = stored.schema_version;
        let current = definition.upgrade(stored)?;
        match self.repository.save(&current) {
            Ok(()) => tracing::info!(
                key = definition.key(),
                from,
                to = current.schema_version,
                "setting upgraded"
            ),
            Err(error) => {
                tracing::warn!(key = definition.key(), %error, "the upgraded setting cannot be written back");
            }
        }
        Ok(Some(current.value))
    }

    /// Saves `value` as `definition`'s setting, in its current shape.
    pub(crate) fn write(
        &self,
        definition: &SettingDefinition,
        value: Value,
    ) -> Result<(), SettingsError> {
        self.repository.save(&definition.current(value))
    }

    /// Saves each `(definition, value)` in its current shape, all or none.
    pub(crate) fn write_all(
        &self,
        values: impl IntoIterator<Item = (SettingDefinition, Value)>,
    ) -> Result<(), SettingsError> {
        let settings: Vec<StoredSetting> = values
            .into_iter()
            .map(|(definition, value)| definition.current(value))
            .collect();
        if settings.is_empty() {
            return Ok(());
        }
        self.repository.save_all(&settings)
    }
}
