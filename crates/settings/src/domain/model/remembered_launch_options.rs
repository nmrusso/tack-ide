use serde_json::{Map, Value};

use crate::domain::model::setting_definition::SettingDefinition;
use crate::domain::types::settings_error::SettingsError;

/// The launch options last used to create a session, per project and provider
/// (`sessions.lastLaunchOptions`). Shape 1: a JSON object `{ "<projectId>/<provider>":
/// <options> }`; the options' own shape belongs to the Provider module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RememberedLaunchOptions {
    entries: Map<String, Value>,
}

impl RememberedLaunchOptions {
    pub const KEY: &'static str = "sessions.lastLaunchOptions";

    pub fn definition() -> SettingDefinition {
        SettingDefinition::new(Self::KEY, Vec::new())
    }

    pub fn from_value(value: Value) -> Result<Self, SettingsError> {
        match value {
            Value::Object(entries) => Ok(Self { entries }),
            other => Err(SettingsError::InvalidValue {
                key: Self::KEY.to_owned(),
                reason: format!("not an object: {other}"),
            }),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Object(self.entries.clone())
    }

    /// The options remembered for `provider` in `project`.
    pub fn get(&self, project: &str, provider: &str) -> Option<&Value> {
        self.entries.get(&entry_key(project, provider))
    }

    /// Remembers `options` for `provider` in `project` (replacing what was there).
    pub fn remember(&mut self, project: &str, provider: &str, options: Value) {
        self.entries.insert(entry_key(project, provider), options);
    }
}

fn entry_key(project: &str, provider: &str) -> String {
    format!("{project}/{provider}")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn options_are_kept_per_project_and_provider_and_round_trip() {
        let mut remembered = RememberedLaunchOptions::default();
        remembered.remember("p1", "claude", json!({ "provider": "claude" }));
        remembered.remember(
            "p1",
            "claude",
            json!({ "provider": "claude", "model": "opus" }),
        );

        let read = RememberedLaunchOptions::from_value(remembered.to_value()).expect("object");

        assert_eq!(
            read.get("p1", "claude"),
            Some(&json!({ "provider": "claude", "model": "opus" }))
        );
        assert_eq!(read.get("p1", "codex"), None);
        assert_eq!(read.get("p2", "claude"), None);
    }

    #[test]
    fn a_value_that_is_not_an_object_is_invalid() {
        assert!(RememberedLaunchOptions::from_value(json!([1])).is_err());
    }
}
