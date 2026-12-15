use serde::Deserialize;

/// Give a session a new name (trimmed, 1–60 characters).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RenameSessionCommand {
    pub session_id: String,
    pub name: String,
}
