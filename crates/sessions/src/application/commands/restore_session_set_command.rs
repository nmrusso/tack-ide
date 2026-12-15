use serde::Deserialize;

/// Bring a session set back: one session per entry (the one it was saved from, or a new one
/// while that one is open), open and awaiting its launch (the UI
/// launches each: `restoreSession` to resume its conversation, `restartSession` to start it
/// fresh). The project's open sessions are not touched. With `forget` the set is deleted
/// ("restore and forget"); otherwise it stays, its entries held by those sessions.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSessionSetCommand {
    pub set_id: String,
    pub forget: bool,
}
