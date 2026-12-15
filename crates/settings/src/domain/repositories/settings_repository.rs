use crate::domain::model::stored_setting::StoredSetting;
use crate::domain::types::settings_error::SettingsError;

/// Port: where settings live, one value per key. A save that cannot be persisted fails with
/// `StorageReadOnly` (the database only accepts reads) or `Storage`.
pub(crate) trait SettingsRepository: Send + Sync {
    /// The stored setting of `key`; `None` when it was never saved.
    fn get(&self, key: &str) -> Result<Option<StoredSetting>, SettingsError>;
    /// Inserts or replaces the setting of its key.
    fn save(&self, setting: &StoredSetting) -> Result<(), SettingsError>;
    /// Inserts or replaces each setting, all or none (one transaction): a failure leaves every
    /// key as it was.
    fn save_all(&self, settings: &[StoredSetting]) -> Result<(), SettingsError>;
}
