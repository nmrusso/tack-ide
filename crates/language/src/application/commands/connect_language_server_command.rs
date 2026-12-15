use serde::Deserialize;

/// Connect the editor's client to a running server: its messages go there from now on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConnectLanguageServerCommand {
    pub server_id: String,
}
