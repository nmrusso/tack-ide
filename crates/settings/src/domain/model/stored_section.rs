use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::domain::model::setting_definition::SettingDefinition;
use crate::domain::types::setting_upgrade::SettingUpgrade;
use crate::domain::types::settings_error::SettingsError;

/// A section of the app settings stored as one versioned JSON value under `KEY`
/// (TECHNICAL.md §6.1). Missing fields read as their defaults; a value that breaks a rule is
/// invalid (the section then falls back to its defaults).
pub trait StoredSection: Serialize + DeserializeOwned + Default {
    const KEY: &'static str;

    /// The pure upgrades of the stored shape: `upgrades()[0]` takes version 1 to 2, and so on.
    fn upgrades() -> Vec<SettingUpgrade> {
        Vec::new()
    }

    /// `self` if it keeps every rule of the section.
    fn validated(self) -> Result<Self, SettingsError>;

    fn definition() -> SettingDefinition {
        SettingDefinition::new(Self::KEY, Self::upgrades())
    }

    /// The section from its stored value (already upgraded to the current shape).
    fn from_value(value: Value) -> Result<Self, SettingsError> {
        let invalid = |reason: String| SettingsError::InvalidValue {
            key: Self::KEY.to_owned(),
            reason,
        };
        serde_json::from_value::<Self>(value)
            .map_err(|error| invalid(error.to_string()))?
            .validated()
            .map_err(|error| invalid(error.to_string()))
    }

    fn to_value(&self) -> Value {
        // Sections are plain data (strings, numbers, maps with string keys): always JSON.
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}
