use serde::Deserialize;

/// Save a project's open sessions into an existing set ("save current set"), in place of what it
/// held: like `SaveSessionSetCommand`, keeping the set's id and name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionSetCommand {
    pub set_id: String,
    /// The sessions to save (open, of the set's project); absent: all its open sessions.
    #[serde(default)]
    #[specta(optional)]
    pub session_ids: Option<Vec<String>>,
    pub layout_json: String,
    pub close_sessions: bool,
}
