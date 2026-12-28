use serde::Deserialize;

/// The picture at a path printed in the terminal of a session, to show it while the mouse rests
/// on it. The path is not the session's for that.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PreviewPrintedImageQuery {
    pub session_id: String,
    /// As printed, like the one of a click (`RecordPrintedPathCommand`).
    pub path: String,
}
