use settings::ReadSettingsQuery;
use settings::wiring::SettingsHandlers;

use crate::application::ports::new_project_defaults::NewProjectDefaults;
use crate::domain::types::worktree_mode::WorktreeMode;

/// `NewProjectDefaults` on the Settings module's contract (`ReadSettings`, shared from memory). A
/// setting that cannot be read is the built-in default (`off`).
pub(crate) struct ModuleNewProjectDefaults {
    settings: SettingsHandlers,
}

impl ModuleNewProjectDefaults {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }
}

impl NewProjectDefaults for ModuleNewProjectDefaults {
    fn worktree_mode(&self) -> WorktreeMode {
        match self.settings.read_settings.handle(ReadSettingsQuery {}) {
            Ok(settings) => WorktreeMode::parse(settings.general.default_worktree_mode.as_str())
                .unwrap_or_default(),
            Err(error) => {
                tracing::warn!(%error, "the settings cannot be read; new projects use worktree mode off");
                WorktreeMode::default()
            }
        }
    }
}
