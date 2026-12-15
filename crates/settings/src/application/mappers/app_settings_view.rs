use std::collections::BTreeMap;

use serde::Serialize;

use crate::application::mappers::assistant_settings_view::AssistantSettingsView;
use crate::application::mappers::general_settings_view::GeneralSettingsView;
use crate::application::mappers::language_server_command_view::LanguageServerCommandView;
use crate::application::mappers::terminal_settings_view::TerminalSettingsView;
use crate::domain::model::app_settings::AppSettings;

/// Every app setting, for the UI (and other modules through `GetSettings`).
///
/// - `keybindings`: the user's overrides, action id → binding (`"Ctrl+Shift+K"`) or `null`
///   (unbound); an action not listed keeps its default.
/// - `languageServers`: language id → the command serving it instead of the built-in server.
/// - `assistant`: the editor's code assistant (Settings → Assistant).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsView {
    pub general: GeneralSettingsView,
    pub terminal: TerminalSettingsView,
    pub keybindings: BTreeMap<String, Option<String>>,
    pub language_servers: BTreeMap<String, LanguageServerCommandView>,
    pub assistant: AssistantSettingsView,
}

impl From<&AppSettings> for AppSettingsView {
    fn from(settings: &AppSettings) -> Self {
        Self {
            general: GeneralSettingsView::new(settings.ui_language, &settings.general),
            terminal: TerminalSettingsView::from(&settings.terminal),
            keybindings: settings
                .keybindings
                .iter()
                .map(|(action, binding)| (action.clone(), binding.clone()))
                .collect(),
            language_servers: settings
                .language_servers
                .iter()
                .map(|(language, server)| (language.clone(), server.into()))
                .collect(),
            assistant: AssistantSettingsView::from(&settings.assistant),
        }
    }
}
