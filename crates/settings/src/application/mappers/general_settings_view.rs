use serde::Serialize;

use crate::application::mappers::default_worktree_mode_view::DefaultWorktreeModeView;
use crate::application::mappers::ui_language_view::UiLanguageView;
use crate::domain::model::general_settings::GeneralSettings;
use crate::domain::types::ui_language::UiLanguage;

/// Settings → General for the UI. `shell` is `null` while the user's `$SHELL` is used; times
/// are in seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GeneralSettingsView {
    pub ui_language: UiLanguageView,
    pub shell: Option<String>,
    pub default_worktree_mode: DefaultWorktreeModeView,
    pub lsp_idle_grace_secs: u32,
    pub stall_tool_after_secs: u32,
    pub stall_silent_after_secs: u32,
    /// Seconds between background samples of the app's total CPU and memory; `0`: off.
    pub resource_total_refresh_secs: u32,
}

impl GeneralSettingsView {
    pub(crate) fn new(ui_language: UiLanguage, general: &GeneralSettings) -> Self {
        Self {
            ui_language: ui_language.into(),
            shell: general.shell.clone(),
            default_worktree_mode: general.default_worktree_mode.into(),
            lsp_idle_grace_secs: general.lsp_idle_grace_secs,
            stall_tool_after_secs: general.stall_tool_after_secs,
            stall_silent_after_secs: general.stall_silent_after_secs,
            resource_total_refresh_secs: general.resource_total_refresh_secs,
        }
    }
}
