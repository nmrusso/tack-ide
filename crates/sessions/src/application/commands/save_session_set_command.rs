use serde::Deserialize;

/// Put a project's open sessions away under `name` (a new session set): each one's name,
/// provider, launch options, folder, worktree and conversation, and the panes' arrangement
/// (`layoutJson`, kept as given). With `closeSessions` they are then closed (parking: their
/// processes stop, their conversations stay resumable).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SaveSessionSetCommand {
    pub project_id: String,
    /// Trimmed, 1 to 60 characters; it may repeat another set's.
    pub name: String,
    /// The sessions to save (open, of the project); absent: all its open sessions.
    #[serde(default)]
    #[specta(optional)]
    pub session_ids: Option<Vec<String>>,
    /// The UI's pane arrangement, naming sessions by id (an entry's `layoutSlot`).
    pub layout_json: String,
    pub close_sessions: bool,
}
