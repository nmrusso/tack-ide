use settings::ReadSettingsQuery;
use settings::wiring::SettingsHandlers;

use crate::application::ports::shell_preference::ShellPreference;

/// `ShellPreference` on the Settings module's contract (`ReadSettings`, shared from memory).
/// Settings that cannot be read leave the user's `$SHELL`.
pub(crate) struct ModuleShellPreference {
    settings: SettingsHandlers,
}

impl ModuleShellPreference {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }
}

impl ShellPreference for ModuleShellPreference {
    fn shell(&self) -> Option<String> {
        match self.settings.read_settings.handle(ReadSettingsQuery {}) {
            Ok(settings) => settings.general.shell.clone(),
            Err(error) => {
                tracing::warn!(%error, "the settings cannot be read; terminals run $SHELL");
                None
            }
        }
    }
}
