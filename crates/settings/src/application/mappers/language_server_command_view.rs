use serde::{Deserialize, Serialize};

use crate::domain::model::language_server_command::LanguageServerCommand;

/// The server command of one language: a program (name on `PATH` or absolute path) and its
/// arguments.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LanguageServerCommandView {
    pub command: String,
    #[serde(default)]
    #[specta(optional)]
    pub args: Vec<String>,
}

impl From<&LanguageServerCommand> for LanguageServerCommandView {
    fn from(server: &LanguageServerCommand) -> Self {
        Self {
            command: server.command.clone(),
            args: server.args.clone(),
        }
    }
}
