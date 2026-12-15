use serde::Deserialize;

/// Delete a session set (its sessions, open or not, are not touched).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSessionSetCommand {
    pub set_id: String,
}
