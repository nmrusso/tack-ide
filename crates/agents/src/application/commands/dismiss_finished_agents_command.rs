use serde::Deserialize;

/// Clear every ended subagent of a session from its lists; running ones stay.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DismissFinishedAgentsCommand {
    pub session_id: String,
}
