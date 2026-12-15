use crate::domain::model::assistant_settings::AssistantSettings;
use crate::domain::model::general_settings::GeneralSettings;
use crate::domain::model::keybinding_overrides::KeybindingOverrides;
use crate::domain::model::language_server_mapping::LanguageServerMapping;
use crate::domain::model::terminal_settings::TerminalSettings;
use crate::domain::types::settings_section::SettingsSection;
use crate::domain::types::ui_language::UiLanguage;

/// Every app-wide setting (TECHNICAL.md §3.5 Settings). Each part is stored under its own key
/// with its own shape version; per-project settings belong to the Project module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppSettings {
    pub ui_language: UiLanguage,
    pub general: GeneralSettings,
    pub terminal: TerminalSettings,
    pub keybindings: KeybindingOverrides,
    pub language_servers: LanguageServerMapping,
    pub assistant: AssistantSettings,
}

impl AppSettings {
    /// `section` back to its defaults (General includes the UI language: it is on that page).
    pub fn reset(&mut self, section: SettingsSection) {
        match section {
            SettingsSection::General => {
                self.ui_language = UiLanguage::default();
                self.general = GeneralSettings::default();
            }
            SettingsSection::Terminal => self.terminal = TerminalSettings::default(),
            SettingsSection::Keyboard => self.keybindings = KeybindingOverrides::default(),
            SettingsSection::LanguageServers => {
                self.language_servers = LanguageServerMapping::default();
            }
            SettingsSection::Assistant => self.assistant = AssistantSettings::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::types::default_worktree_mode::DefaultWorktreeMode;

    fn customized() -> AppSettings {
        let mut settings = AppSettings {
            ui_language: UiLanguage::Es,
            ..AppSettings::default()
        };
        settings.general.default_worktree_mode = DefaultWorktreeMode::Create;
        settings.terminal.font_size = 16.0;
        settings.keybindings.set("a", Some("F3")).expect("set");
        settings
            .language_servers
            .set("rust", "ra", &[])
            .expect("set");
        settings
    }

    #[test]
    fn resetting_a_section_leaves_the_others_alone() {
        let mut settings = customized();
        settings.reset(SettingsSection::Terminal);
        assert_eq!(settings.terminal, TerminalSettings::default());
        assert_eq!(settings.ui_language, UiLanguage::Es);
        assert_eq!(
            settings.general.default_worktree_mode,
            DefaultWorktreeMode::Create
        );
        assert!(settings.keybindings.get("a").is_some());
    }

    #[test]
    fn resetting_general_resets_the_ui_language_too() {
        let mut settings = customized();
        settings.reset(SettingsSection::General);
        assert_eq!(settings.ui_language, UiLanguage::System);
        assert_eq!(settings.general, GeneralSettings::default());

        settings.reset(SettingsSection::Keyboard);
        settings.reset(SettingsSection::LanguageServers);
        assert_eq!(settings.keybindings, KeybindingOverrides::default());
        assert_eq!(settings.language_servers, LanguageServerMapping::default());

        settings.assistant.timeout_secs = 60;
        settings.reset(SettingsSection::Assistant);
        assert_eq!(settings.assistant, AssistantSettings::default());
    }
}
