use serde::Deserialize;

/// A page of a subagent's transcript: from line `fromLine` (0-based), or its last lines when
/// absent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadAgentTranscriptQuery {
    pub session_id: String,
    pub agent_id: String,
    #[serde(default)]
    #[specta(optional)]
    pub from_line: Option<u32>,
}
