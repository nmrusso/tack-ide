use serde::Deserialize;

/// Show a document of a session in the system's file manager.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RevealDocumentCommand {
    pub session_id: String,
    /// As the list gives it.
    pub path: String,
}
