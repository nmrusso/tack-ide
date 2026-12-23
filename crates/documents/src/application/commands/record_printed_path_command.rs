use serde::Deserialize;

/// The user clicked a path in the terminal of a session: any regular file, a document or not, is
/// the session's from now on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RecordPrintedPathCommand {
    pub session_id: String,
    /// As printed: absolute, `~/…`, a `file://` address or relative to where the session works,
    /// with or without the line it points at.
    pub path: String,
}
