use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::model::language_server_command::LanguageServerCommand;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::types::settings_error::SettingsError;

/// The user's language → server overrides (TECHNICAL.md §3.5 Language): a language listed here
/// is served by its command instead of the built-in server. Language ids are the editor's
/// (`python`, `typescriptreact`…), lowercase. Stored under `languageServers`, shape 1.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LanguageServerMapping {
    servers: BTreeMap<String, LanguageServerCommand>,
}

impl LanguageServerMapping {
    const MAX_LANGUAGE: usize = 64;

    pub fn get(&self, language: &str) -> Option<&LanguageServerCommand> {
        self.servers.get(&language.trim().to_ascii_lowercase())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &LanguageServerCommand)> {
        self.servers.iter()
    }

    /// Serves `language` with `command` and `args`.
    pub fn set(
        &mut self,
        language: &str,
        command: &str,
        args: &[String],
    ) -> Result<(), SettingsError> {
        let language = Self::language(language)?;
        let command =
            LanguageServerCommand::new(&format!("languageServers.{language}"), command, args)?;
        self.servers.insert(language, command);
        Ok(())
    }

    /// Back to the built-in server of `language`.
    pub fn reset(&mut self, language: &str) {
        self.servers.remove(&language.trim().to_ascii_lowercase());
    }

    /// A language id as the Language module accepts it: letters, digits, `-`, `_`, `.`.
    fn language(text: &str) -> Result<String, SettingsError> {
        let id = text.trim().to_ascii_lowercase();
        let valid = !id.is_empty()
            && id.len() <= Self::MAX_LANGUAGE
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if valid {
            Ok(id)
        } else {
            Err(SettingsError::invalid_input(
                "languageServers",
                format!("`{text}` is not a language id"),
            ))
        }
    }
}

impl StoredSection for LanguageServerMapping {
    const KEY: &'static str = "languageServers";

    fn validated(self) -> Result<Self, SettingsError> {
        let mut checked = Self::default();
        for (language, server) in &self.servers {
            checked.set(language, &server.command, &server.args)?;
        }
        Ok(checked)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_language_gets_its_command_until_reset() {
        let mut mapping = LanguageServerMapping::default();
        mapping
            .set(
                " Python ",
                "basedpyright-langserver",
                &["--stdio".to_owned()],
            )
            .expect("set");

        assert_eq!(
            mapping.get("python").map(|server| server.command.as_str()),
            Some("basedpyright-langserver")
        );
        mapping.reset("PYTHON");
        assert_eq!(mapping.get("python"), None);
    }

    #[test]
    fn languages_and_commands_are_checked() {
        let mut mapping = LanguageServerMapping::default();
        assert!(mapping.set("", "x", &[]).is_err());
        assert!(mapping.set("c sharp", "x", &[]).is_err());
        assert!(matches!(
            mapping.set("rust", " ", &[]),
            Err(SettingsError::InvalidInput { field, .. }) if field == "languageServers.rust"
        ));
    }

    #[test]
    fn it_is_stored_as_a_map_of_commands() {
        let mut mapping = LanguageServerMapping::default();
        mapping.set("rust", "ra-multiplex", &[]).expect("set");

        let value = mapping.to_value();

        assert_eq!(
            value,
            json!({ "rust": { "command": "ra-multiplex", "args": [] } })
        );
        assert_eq!(LanguageServerMapping::from_value(value), Ok(mapping));
        assert!(LanguageServerMapping::from_value(json!({ "rust": { "command": "" } })).is_err());
    }
}
