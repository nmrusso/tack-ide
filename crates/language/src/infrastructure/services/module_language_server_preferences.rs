use std::sync::Arc;
use std::time::Duration;

use settings::wiring::SettingsHandlers;
use settings::{AppSettings, ReadSettingsQuery};

use crate::application::ports::language_server_preferences::LanguageServerPreferences;
use crate::domain::model::language_id::LanguageId;
use crate::domain::model::language_server_spec::LanguageServerSpec;

/// `LanguageServerPreferences` on the Settings module's contract (`ReadSettings`, shared from
/// memory): the LSP idle grace of Settings → General and the language → command overrides.
/// Settings that cannot be read change nothing.
pub(crate) struct ModuleLanguageServerPreferences {
    settings: SettingsHandlers,
}

impl ModuleLanguageServerPreferences {
    pub(crate) fn new(settings: SettingsHandlers) -> Self {
        Self { settings }
    }

    fn read(&self) -> Option<Arc<AppSettings>> {
        self.settings
            .read_settings
            .handle(ReadSettingsQuery {})
            .inspect_err(|error| tracing::warn!(%error, "the settings cannot be read; configured language servers"))
            .ok()
    }
}

impl LanguageServerPreferences for ModuleLanguageServerPreferences {
    fn stop_grace(&self) -> Option<Duration> {
        self.read()
            .map(|settings| Duration::from_secs(u64::from(settings.general.lsp_idle_grace_secs)))
    }

    fn servers(&self) -> Vec<LanguageServerSpec> {
        let Some(settings) = self.read() else {
            return Vec::new();
        };
        settings
            .language_servers
            .iter()
            .filter_map(|(language, server)| {
                let language = LanguageId::new(language).ok()?;
                Some(LanguageServerSpec::new(
                    vec![language],
                    server.command.clone(),
                    server.args.clone(),
                    String::new(),
                ))
            })
            .collect()
    }
}
