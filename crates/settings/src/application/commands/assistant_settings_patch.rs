use providers::ProviderKindView;
use serde::Deserialize;

/// Changes to Settings → Assistant; a field left out stays as it is. A model `""` goes back to
/// the CLI's own default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AssistantSettingsPatch {
    #[serde(default)]
    #[specta(optional)]
    pub provider: Option<ProviderKindView>,
    #[serde(default)]
    #[specta(optional)]
    pub claude_model: Option<String>,
    #[serde(default)]
    #[specta(optional)]
    pub codex_model: Option<String>,
    #[serde(default)]
    #[specta(optional)]
    pub load_project_context: Option<bool>,
    #[serde(default)]
    #[specta(optional)]
    pub timeout_secs: Option<u32>,
}
