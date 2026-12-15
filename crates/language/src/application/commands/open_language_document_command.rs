use serde::Deserialize;

/// The editor opened a document: make sure the server for its language runs in the root
/// (start it if needed) and register the document on it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenLanguageDocumentCommand {
    /// Absolute directory the server analyses (the session's current directory).
    pub root: String,
    /// LSP language id of the document (`typescript`, `rust`, `shellscript`…).
    pub language_id: String,
    /// Absolute path of the document.
    pub path: String,
}
