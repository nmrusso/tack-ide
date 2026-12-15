use crate::application::services::setting_store::SettingStore;
use crate::domain::model::remembered_launch_options::RememberedLaunchOptions;
use crate::domain::types::settings_error::SettingsError;

/// The remembered launch options, through the setting store (shared by remembering and
/// reading the defaults).
#[derive(Clone)]
pub(crate) struct LaunchOptionsMemory {
    store: SettingStore,
}

impl LaunchOptionsMemory {
    pub(crate) fn new(store: SettingStore) -> Self {
        Self { store }
    }

    /// What is remembered; an unusable stored value reads as nothing remembered.
    pub(crate) fn read(&self) -> Result<RememberedLaunchOptions, SettingsError> {
        let read = self
            .store
            .read(&RememberedLaunchOptions::definition())
            .and_then(|value| value.map(RememberedLaunchOptions::from_value).transpose());
        match read {
            Ok(remembered) => Ok(remembered.unwrap_or_default()),
            Err(error) if error.is_unusable_value() => {
                tracing::warn!(%error, "the remembered launch options cannot be used; starting over");
                Ok(RememberedLaunchOptions::default())
            }
            Err(error) => Err(error),
        }
    }

    pub(crate) fn write(&self, remembered: &RememberedLaunchOptions) -> Result<(), SettingsError> {
        self.store.write(
            &RememberedLaunchOptions::definition(),
            remembered.to_value(),
        )
    }
}
