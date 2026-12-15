use serde::Deserialize;

/// The editor closed a document it had opened on a server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloseLanguageDocumentCommand {
    pub server_id: String,
    /// Absolute path of the document, as it was opened.
    pub path: String,
}
