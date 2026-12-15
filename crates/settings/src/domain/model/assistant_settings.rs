use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::domain::model::setting_text::setting_text;
use crate::domain::model::stored_section::StoredSection;
use crate::domain::types::assistant_provider::AssistantProvider;
use crate::domain::types::settings_error::SettingsError;

/// The code assistant of the editor (TECHNICAL.md §3.5 Assistant): which CLI it runs on, the
/// model of each one (`None`: the CLI's own default), whether the worktree's instructions and
/// skills (CLAUDE.md / AGENTS.md) are loaded, and how long one request may take. Stored under
/// `assistant`, shape 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssistantSettings {
    pub provider: AssistantProvider,
    pub claude_model: Option<String>,
    pub codex_model: Option<String>,
    pub load_project_context: bool,
    /// Seconds one request may run before it is stopped.
    pub timeout_secs: u32,
}

impl AssistantSettings {
    pub const DEFAULT_TIMEOUT_SECS: u32 = 120;
    pub const TIMEOUT_SECS: RangeInclusive<u32> = 10..=900;
    const MAX_MODEL: usize = 128;

    /// `model` if it can be passed to a CLI as a model name: one word (no spaces or control
    /// characters), not starting with `-` (it would read as a flag), at most 128 characters.
    pub fn model_name(field: &str, model: &str) -> Result<String, SettingsError> {
        let model = setting_text(field, model, Self::MAX_MODEL)?;
        if model.chars().any(char::is_whitespace) {
            return Err(SettingsError::invalid_input(
                field,
                "must be one word (no spaces)",
            ));
        }
        if model.starts_with('-') {
            return Err(SettingsError::invalid_input(
                field,
                "must not start with `-`",
            ));
        }
        Ok(model)
    }
}

impl Default for AssistantSettings {
    fn default() -> Self {
        Self {
            provider: AssistantProvider::default(),
            claude_model: None,
            codex_model: None,
            load_project_context: true,
            timeout_secs: Self::DEFAULT_TIMEOUT_SECS,
        }
    }
}

impl StoredSection for AssistantSettings {
    const KEY: &'static str = "assistant";

    fn validated(mut self) -> Result<Self, SettingsError> {
        self.claude_model = self
            .claude_model
            .map(|model| Self::model_name("assistant.claudeModel", &model))
            .transpose()?;
        self.codex_model = self
            .codex_model
            .map(|model| Self::model_name("assistant.codexModel", &model))
            .transpose()?;
        if !Self::TIMEOUT_SECS.contains(&self.timeout_secs) {
            return Err(SettingsError::invalid_input(
                "assistant.timeoutSecs",
                format!(
                    "must be between {} and {} seconds",
                    Self::TIMEOUT_SECS.start(),
                    Self::TIMEOUT_SECS.end()
                ),
            ));
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn defaults_are_claude_its_default_model_the_project_context_and_two_minutes() {
        let settings = AssistantSettings::default();
        assert_eq!(settings.provider, AssistantProvider::Claude);
        assert_eq!(settings.claude_model, None);
        assert!(settings.load_project_context);
        assert_eq!(settings.timeout_secs, 120);
        assert_eq!(settings.clone().validated(), Ok(settings));
    }

    #[test]
    fn a_model_is_one_trimmed_word_that_is_not_a_flag() {
        assert_eq!(
            AssistantSettings::model_name("f", " claude-haiku-4-5 "),
            Ok("claude-haiku-4-5".to_owned())
        );
        assert!(AssistantSettings::model_name("f", "opus[1m]").is_ok());
        assert!(AssistantSettings::model_name("f", "").is_err());
        assert!(AssistantSettings::model_name("f", "a b").is_err());
        assert!(AssistantSettings::model_name("f", "-x").is_err());
        assert!(AssistantSettings::model_name("f", &"m".repeat(129)).is_err());
    }

    #[test]
    fn the_timeout_has_a_range() {
        let with = |secs| AssistantSettings {
            timeout_secs: secs,
            ..AssistantSettings::default()
        };
        assert!(with(9).validated().is_err());
        assert!(with(10).validated().is_ok());
        assert!(with(900).validated().is_ok());
        assert!(with(901).validated().is_err());
    }

    #[test]
    fn it_is_stored_camel_case_at_shape_one_and_missing_fields_read_as_defaults() {
        let settings = AssistantSettings {
            provider: AssistantProvider::Codex,
            codex_model: Some("gpt-5-codex".to_owned()),
            ..AssistantSettings::default()
        };
        let value = settings.to_value();
        assert_eq!(value["provider"], json!("codex"));
        assert_eq!(value["codexModel"], json!("gpt-5-codex"));
        assert_eq!(value["loadProjectContext"], json!(true));
        assert_eq!(AssistantSettings::from_value(value), Ok(settings));
        assert_eq!(
            AssistantSettings::from_value(json!({ "timeoutSecs": 60 })).map(|s| s.timeout_secs),
            Ok(60)
        );
        assert!(AssistantSettings::from_value(json!({ "timeoutSecs": 1 })).is_err());
        assert_eq!(AssistantSettings::definition().key(), "assistant");
        assert_eq!(AssistantSettings::definition().schema_version(), 1);
    }
}
