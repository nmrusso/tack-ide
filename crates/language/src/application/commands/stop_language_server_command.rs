use serde::Deserialize;

/// Stop a language server (shutdown + exit, then its process is ended).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopLanguageServerCommand {
    pub server_id: String,
}
