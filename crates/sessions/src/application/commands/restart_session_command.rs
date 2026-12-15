use serde::Deserialize;

/// Start a session's CLI again (a new CLI session), in a terminal of `cols` × `rows`. A running
/// one is stopped first.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestartSessionCommand {
    pub session_id: String,
    pub cols: u16,
    pub rows: u16,
}
