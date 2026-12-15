use tauri::State;

use crate::application::mappers::language_server_view::LanguageServerView;
use crate::application::queries::list_language_servers_query::ListLanguageServersQuery;
use crate::wiring::LanguageHandlers;

/// The live language servers, oldest first.
#[tauri::command]
pub fn list_language_servers(language: State<'_, LanguageHandlers>) -> Vec<LanguageServerView> {
    language
        .list_language_servers
        .handle(ListLanguageServersQuery)
}
