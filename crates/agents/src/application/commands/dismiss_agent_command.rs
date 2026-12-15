use serde::Deserialize;

/// Clear an ended subagent from the session's lists (sidebar and Subagents tab).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DismissAgentCommand {
    pub session_id: String,
    pub agent_id: String,
}
