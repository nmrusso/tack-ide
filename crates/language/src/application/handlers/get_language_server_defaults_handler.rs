use std::collections::BTreeMap;

use crate::application::mappers::language_server_default_view::LanguageServerDefaultView;
use crate::application::queries::get_language_server_defaults_query::GetLanguageServerDefaultsQuery;
use crate::application::services::language_server_settings::LanguageServerSettings;

/// The configured (built-in) language → server table, by language id, without the user's
/// overrides: Settings → Language servers shows it next to them.
pub struct GetLanguageServerDefaultsHandler {
    settings: LanguageServerSettings,
}

impl GetLanguageServerDefaultsHandler {
    pub(crate) fn new(settings: LanguageServerSettings) -> Self {
        Self { settings }
    }

    pub fn handle(
        &self,
        _query: GetLanguageServerDefaultsQuery,
    ) -> BTreeMap<String, LanguageServerDefaultView> {
        self.settings
            .configured_catalog()
            .by_language()
            .into_iter()
            .map(|(language, spec)| (language.to_string(), LanguageServerDefaultView::from(spec)))
            .collect()
    }
}
