use serde::Deserialize;

use crate::application::mappers::default_worktree_mode_view::DefaultWorktreeModeView;
use crate::application::mappers::ui_language_view::UiLanguageView;

/// Changes to Settings → General; a field left out stays as it is. `shell: ""` goes back to the
/// user's `$SHELL`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettingsPatch {
    #[serde(default)]
    #[specta(optional)]
    pub ui_language: Option<UiLanguageView>,
    #[serde(default)]
    #[specta(optional)]
    pub shell: Option<String>,
    #[serde(default)]
    #[specta(optional)]
    pub default_worktree_mode: Option<DefaultWorktreeModeView>,
    #[serde(default)]
    #[specta(optional)]
    pub lsp_idle_grace_secs: Option<u32>,
    #[serde(default)]
    #[specta(optional)]
    pub stall_tool_after_secs: Option<u32>,
    #[serde(default)]
    #[specta(optional)]
    pub stall_silent_after_secs: Option<u32>,
    /// `0` turns the background total off.
    #[serde(default)]
    #[specta(optional)]
    pub resource_total_refresh_secs: Option<u32>,
}
