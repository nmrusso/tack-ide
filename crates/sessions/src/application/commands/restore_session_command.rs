use serde::Deserialize;

/// Resume a session the previous run left open (its CLI session, conversation included), in a
/// terminal of `cols` × `rows`. Its project is opened again when it is not open.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSessionCommand {
    pub session_id: String,
    pub cols: u16,
    pub rows: u16,
}
