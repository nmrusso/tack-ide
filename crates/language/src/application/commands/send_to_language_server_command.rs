use serde::Deserialize;

/// Pass one JSON-RPC message from the editor to a server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SendToLanguageServerCommand {
    pub server_id: String,
    /// One JSON-RPC message (the body, without the `Content-Length` header).
    pub message: String,
}
