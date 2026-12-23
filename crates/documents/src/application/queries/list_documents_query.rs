use serde::Deserialize;

/// The documents of a session, the most recent first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListDocumentsQuery {
    pub session_id: String,
}
