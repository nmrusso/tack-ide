use serde::Deserialize;

/// Open a document of a session with the system's program for it. Never a program, a script or a
/// shortcut, whoever recorded it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OpenDocumentCommand {
    pub session_id: String,
    /// As the list gives it.
    pub path: String,
}
