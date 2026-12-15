use serde::Deserialize;

/// Give a session set another name (trimmed, 1 to 60 characters).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RenameSessionSetCommand {
    pub set_id: String,
    pub name: String,
}
