use serde::Deserialize;

/// The content of a document of a session, to show it: read only.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadDocumentQuery {
    pub session_id: String,
    /// As the list gives it.
    pub path: String,
}
