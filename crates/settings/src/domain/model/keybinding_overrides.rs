use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::model::setting_text::setting_text;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::types::settings_error::SettingsError;

/// The user's shortcut overrides (TECHNICAL.md §5): action id → its binding (`"Ctrl+Shift+K"`),
/// or `None` to leave the action unbound. An action without an entry keeps its default binding
/// (the UI's registry knows the actions and their defaults). Stored under `keybindings`, shape 1.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KeybindingOverrides {
    overrides: BTreeMap<String, Option<String>>,
}

impl KeybindingOverrides {
    const MAX_ACTION_ID: usize = 128;
    const MAX_BINDING: usize = 64;

    pub fn get(&self, action_id: &str) -> Option<&Option<String>> {
        self.overrides.get(action_id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Option<String>)> {
        self.overrides.iter()
    }

    /// Binds `action_id` to `binding` (`None`: unbound) instead of its default.
    pub fn set(&mut self, action_id: &str, binding: Option<&str>) -> Result<(), SettingsError> {
        let action_id = Self::action_id(action_id)?;
        let binding = binding
            .map(|binding| Self::binding(&action_id, binding))
            .transpose()?;
        self.overrides.insert(action_id, binding);
        Ok(())
    }

    /// Back to the default binding of `action_id`.
    pub fn reset(&mut self, action_id: &str) {
        self.overrides.remove(action_id.trim());
    }

    /// An action id: letters, digits and `.`, `_`, `-`, `:`.
    fn action_id(text: &str) -> Result<String, SettingsError> {
        let id = setting_text("keybindings", text, Self::MAX_ACTION_ID)?;
        if id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ':'))
        {
            Ok(id)
        } else {
            Err(SettingsError::invalid_input(
                "keybindings",
                format!("`{id}` is not an action id"),
            ))
        }
    }

    /// A key combination as text: `+`-separated parts, none empty (`Ctrl+Shift+K`, `F1`,
    /// `Ctrl++` is not one). The UI parses the parts.
    fn binding(action_id: &str, text: &str) -> Result<String, SettingsError> {
        let field = format!("keybindings.{action_id}");
        let binding = setting_text(&field, text, Self::MAX_BINDING)?;
        if binding.split('+').any(|part| part.trim().is_empty()) {
            return Err(SettingsError::invalid_input(
                field,
                format!("`{binding}` is not a key combination"),
            ));
        }
        Ok(binding)
    }
}

impl StoredSection for KeybindingOverrides {
    const KEY: &'static str = "keybindings";

    fn validated(self) -> Result<Self, SettingsError> {
        let mut checked = Self::default();
        for (action_id, binding) in &self.overrides {
            checked.set(action_id, binding.as_deref())?;
        }
        Ok(checked)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_action_can_be_rebound_unbound_and_reset() {
        let mut overrides = KeybindingOverrides::default();
        overrides
            .set("palette.open", Some("Ctrl+Shift+P"))
            .expect("set");
        overrides.set("files.toggle", None).expect("unbound");

        assert_eq!(
            overrides.get("palette.open"),
            Some(&Some("Ctrl+Shift+P".to_owned()))
        );
        assert_eq!(overrides.get("files.toggle"), Some(&None));

        overrides.reset("palette.open");
        assert_eq!(overrides.get("palette.open"), None);
    }

    #[test]
    fn ids_and_combinations_are_checked() {
        let mut overrides = KeybindingOverrides::default();
        assert!(overrides.set("", Some("F1")).is_err());
        assert!(overrides.set("bad id", Some("F1")).is_err());
        assert!(overrides.set("ok", Some("Ctrl+")).is_err());
        assert!(overrides.set("ok", Some("  ")).is_err());
        assert!(overrides.set("ok", Some("Ctrl+Shift+K\n")).is_ok());
        assert!(overrides.set("ok", Some("Ctrl+\u{7}")).is_err());
    }

    #[test]
    fn it_is_stored_as_a_plain_map_with_null_for_unbound() {
        let mut overrides = KeybindingOverrides::default();
        overrides.set("a", Some("F2")).expect("set");
        overrides.set("b", None).expect("set");

        let value = overrides.to_value();

        assert_eq!(value, json!({ "a": "F2", "b": null }));
        assert_eq!(KeybindingOverrides::from_value(value), Ok(overrides));
        assert!(KeybindingOverrides::from_value(json!({ "a": "Ctrl+" })).is_err());
        assert_eq!(KeybindingOverrides::definition().schema_version(), 1);
    }
}
