use providers::ProviderKindView;
use serde::Serialize;

use crate::domain::model::assistant_settings::AssistantSettings;
use crate::domain::types::assistant_provider::AssistantProvider;

/// Settings → Assistant for the UI (and the Assist module through `GetSettings`): the CLI the
/// editor's code assistant runs on, each CLI's model (`null`: its own default), whether the
/// worktree's instructions and skills are loaded, and the timeout of one request in seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantSettingsView {
    pub provider: ProviderKindView,
    pub claude_model: Option<String>,
    pub codex_model: Option<String>,
    pub load_project_context: bool,
    pub timeout_secs: u32,
}

impl From<&AssistantSettings> for AssistantSettingsView {
    fn from(settings: &AssistantSettings) -> Self {
        Self {
            provider: match settings.provider {
                AssistantProvider::Claude => ProviderKindView::Claude,
                AssistantProvider::Codex => ProviderKindView::Codex,
            },
            claude_model: settings.claude_model.clone(),
            codex_model: settings.codex_model.clone(),
            load_project_context: settings.load_project_context,
            timeout_secs: settings.timeout_secs,
        }
    }
}
