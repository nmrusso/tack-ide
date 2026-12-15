use std::collections::BTreeMap;

use tauri::State;

use crate::application::mappers::language_server_default_view::LanguageServerDefaultView;
use crate::application::queries::get_language_server_defaults_query::GetLanguageServerDefaultsQuery;
use crate::wiring::LanguageHandlers;

/// The built-in language → server table, by language id (Settings → Language servers shows it
/// as the default of each language).
#[tauri::command]
pub fn language_server_defaults(
    language: State<'_, LanguageHandlers>,
) -> BTreeMap<String, LanguageServerDefaultView> {
    language
        .get_language_server_defaults
        .handle(GetLanguageServerDefaultsQuery)
}
