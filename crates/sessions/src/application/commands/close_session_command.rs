use serde::Deserialize;

/// Close a session: its terminal's whole process session is ended.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloseSessionCommand {
    pub session_id: String,
}
