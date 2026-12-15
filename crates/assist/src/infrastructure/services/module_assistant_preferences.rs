use std::time::Duration;

use providers::ProviderKind;
use settings::wiring::SettingsHandlers;
use settings::{AssistantProvider, ReadSettingsQuery};

use crate::application::ports::assistant_preferences::AssistantPreferences;
use crate::domain::model::assistant_defaults::AssistantDefaults;

/// `AssistantPreferences` on the Settings module's contract (`ReadSettings`, shared from memory):
/// Settings → Assistant. Settings that cannot be read give the defaults.
pub(crate) struct ModuleAssistantPreferences {
    settings: SettingsHandlers,
}

impl ModuleAssistantPreferences {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }
}

impl AssistantPreferences for ModuleAssistantPreferences {
    fn defaults(&self) -> AssistantDefaults {
        let Ok(settings) = self
            .settings
            .read_settings
            .handle(ReadSettingsQuery {})
            .inspect_err(
                |error| tracing::warn!(%error, "the settings cannot be read; assistant defaults"),
            )
        else {
            return AssistantDefaults::default();
        };
        let assistant = &settings.assistant;
        AssistantDefaults {
            provider: match assistant.provider {
                AssistantProvider::Claude => ProviderKind::Claude,
                AssistantProvider::Codex => ProviderKind::Codex,
            },
            claude_model: assistant.claude_model.clone(),
            codex_model: assistant.codex_model.clone(),
            load_project_context: assistant.load_project_context,
            timeout: Duration::from_secs(u64::from(assistant.timeout_secs)),
        }
    }
}
