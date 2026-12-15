use serde_json::Value;

use crate::domain::model::setting_definition::SettingDefinition;
use crate::domain::types::settings_error::SettingsError;

/// The language of the UI: the OS locale (`System`, the default) or one the user chose.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UiLanguage {
    #[default]
    System,
    En,
    Es,
}

impl UiLanguage {
    pub const KEY: &'static str = "ui.language";

    /// Shape 1: a JSON string, `"system"`, `"en"` or `"es"`. No upgrades yet.
    pub fn definition() -> SettingDefinition {
        SettingDefinition::new(Self::KEY, Vec::new())
    }

    /// Reads the stored value.
    ///
    /// # Errors
    ///
    /// `InvalidValue` for anything but `"system"`, `"en"` and `"es"`.
    pub fn from_value(value: &Value) -> Result<Self, SettingsError> {
        match value.as_str() {
            Some("system") => Ok(Self::System),
            Some("en") => Ok(Self::En),
            Some("es") => Ok(Self::Es),
            _ => Err(SettingsError::InvalidValue {
                key: Self::KEY.to_owned(),
                reason: format!("unknown language {value}"),
            }),
        }
    }

    pub fn to_value(self) -> Value {
        Value::from(match self {
            Self::System => "system",
            Self::En => "en",
            Self::Es => "es",
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn round_trips_through_its_stored_value() {
        for language in [UiLanguage::System, UiLanguage::En, UiLanguage::Es] {
            assert_eq!(UiLanguage::from_value(&language.to_value()), Ok(language));
        }
        assert_eq!(UiLanguage::Es.to_value(), json!("es"));
    }

    #[test]
    fn an_unknown_language_is_an_invalid_value() {
        assert!(matches!(
            UiLanguage::from_value(&json!("fr")),
            Err(SettingsError::InvalidValue { .. })
        ));
        assert!(UiLanguage::from_value(&json!(1)).is_err());
    }

    #[test]
    fn follows_the_os_by_default_at_shape_one() {
        assert_eq!(UiLanguage::default(), UiLanguage::System);
        assert_eq!(UiLanguage::definition().key(), "ui.language");
        assert_eq!(UiLanguage::definition().schema_version(), 1);
    }
}
