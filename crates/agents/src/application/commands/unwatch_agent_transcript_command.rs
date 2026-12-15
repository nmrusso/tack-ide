use serde::Deserialize;

/// Stop streaming a subagent's transcript.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UnwatchAgentTranscriptCommand {
    pub session_id: String,
    pub agent_id: String,
}
