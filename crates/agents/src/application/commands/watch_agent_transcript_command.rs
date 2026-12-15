use serde::Deserialize;

/// Stream a subagent's transcript as it grows, from line `fromLine` (0-based; absent: from its
/// current end). Watching the same subagent again replaces the previous watch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchAgentTranscriptCommand {
    pub session_id: String,
    pub agent_id: String,
    #[serde(default)]
    #[specta(optional)]
    pub from_line: Option<u32>,
}
