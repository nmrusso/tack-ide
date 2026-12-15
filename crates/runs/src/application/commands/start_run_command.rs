use serde::Deserialize;

/// Start configuration `configurationKey` of project `projectId` in `worktree` (the context:
/// the session's worktree, or the selected subagent's), for session `sessionId` (and subagent
/// `subagentId`). The terminal starts at `cols`×`rows`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StartRunCommand {
    pub project_id: String,
    pub configuration_key: String,
    pub worktree: String,
    pub session_id: String,
    pub subagent_id: Option<String>,
    pub cols: u16,
    pub rows: u16,
}
