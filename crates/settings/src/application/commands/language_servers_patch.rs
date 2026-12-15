use std::collections::BTreeMap;

use serde::Deserialize;

use crate::application::mappers::language_server_command_view::LanguageServerCommandView;

/// Changes to the language → server overrides, applied in order: `reset` puts languages back on
/// their built-in server, `set` gives languages a command.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServersPatch {
    #[serde(default)]
    #[specta(optional)]
    pub reset: Vec<String>,
    #[serde(default)]
    #[specta(optional)]
    pub set: BTreeMap<String, LanguageServerCommandView>,
}
