use std::sync::{Arc, PoisonError, RwLock};

use crate::application::ports::language_server_preferences::LanguageServerPreferences;
use crate::domain::model::language_server_catalog::LanguageServerCatalog;
use crate::domain::model::language_server_limits::LanguageServerLimits;
use crate::domain::model::language_server_spec::LanguageServerSpec;

/// The language → server map and the limits in effect now: the configured ones, with what the
/// user set on top once `follow` gives the preferences (read on every use; every clone sees
/// them).
#[derive(Clone)]
pub(crate) struct LanguageServerSettings {
    catalog: Arc<LanguageServerCatalog>,
    limits: LanguageServerLimits,
    preferences: Arc<RwLock<Option<Arc<dyn LanguageServerPreferences>>>>,
}

impl LanguageServerSettings {
    pub(crate) fn new(catalog: LanguageServerCatalog, limits: LanguageServerLimits) -> Self {
        Self {
            catalog: Arc::new(catalog),
            limits,
            preferences: Arc::default(),
        }
    }

    /// From now on the user's preferences apply.
    pub(crate) fn follow(&self, preferences: Arc<dyn LanguageServerPreferences>) {
        *self
            .preferences
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(preferences);
    }

    /// The configured map, without the user's preferences (the built-in defaults).
    pub(crate) fn configured_catalog(&self) -> &LanguageServerCatalog {
        &self.catalog
    }

    /// The limits now: the user's grace period, the configured live server limit.
    pub(crate) fn limits(&self) -> LanguageServerLimits {
        match self
            .preferences()
            .and_then(|preferences| preferences.stop_grace())
        {
            Some(grace) => LanguageServerLimits::new(grace, self.limits.max_live()),
            None => self.limits,
        }
    }

    /// The map now: the user's servers over the configured ones. A user server running the
    /// same program as the one it replaces keeps its install command.
    pub(crate) fn catalog(&self) -> LanguageServerCatalog {
        let Some(preferences) = self.preferences() else {
            return LanguageServerCatalog::clone(&self.catalog);
        };
        preferences.servers().into_iter().fold(
            LanguageServerCatalog::clone(&self.catalog),
            |catalog, spec| {
                let install = spec
                    .languages()
                    .iter()
                    .filter_map(|language| self.catalog.spec_for(language))
                    .find(|built_in| built_in.program() == spec.program())
                    .map(|built_in| built_in.install_command().to_owned());
                let spec = match install {
                    Some(install) if spec.install_command().is_empty() => LanguageServerSpec::new(
                        spec.languages().to_vec(),
                        spec.program(),
                        spec.args().to_vec(),
                        install,
                    ),
                    _ => spec,
                };
                catalog.with_server(spec)
            },
        )
    }

    fn preferences(&self) -> Option<Arc<dyn LanguageServerPreferences>> {
        self.preferences
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}
