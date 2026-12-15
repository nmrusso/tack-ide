use serde::Deserialize;

use crate::application::commands::assistant_settings_patch::AssistantSettingsPatch;
use crate::application::commands::general_settings_patch::GeneralSettingsPatch;
use crate::application::commands::keybindings_patch::KeybindingsPatch;
use crate::application::commands::language_servers_patch::LanguageServersPatch;
use crate::application::commands::terminal_settings_patch::TerminalSettingsPatch;

/// Change some settings: only what is given changes. Everything is checked before anything is
/// saved; a change that breaks a rule is rejected whole (`invalidInput`, naming the field).
#[derive(Debug, Clone, Default, PartialEq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsCommand {
    #[serde(default)]
    #[specta(optional)]
    pub general: Option<GeneralSettingsPatch>,
    #[serde(default)]
    #[specta(optional)]
    pub terminal: Option<TerminalSettingsPatch>,
    #[serde(default)]
    #[specta(optional)]
    pub keybindings: Option<KeybindingsPatch>,
    #[serde(default)]
    #[specta(optional)]
    pub language_servers: Option<LanguageServersPatch>,
    #[serde(default)]
    #[specta(optional)]
    pub assistant: Option<AssistantSettingsPatch>,
}
