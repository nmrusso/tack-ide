use serde::Deserialize;

/// Stream a session's terminal output to the caller's channel: its recent output first, then
/// live (a channel attached before gets nothing more).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AttachSessionOutputCommand {
    pub session_id: String,
}
