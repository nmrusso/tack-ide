use serde::Deserialize;

/// The subagent notification texts in the user's language (from the UI's translations).
/// `silent`: the body when a subagent goes silent; `{minutes}` is replaced by how long.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetAgentNotificationTextsCommand {
    pub silent: String,
}
