use serde::Deserialize;

/// The bodies of the OS notifications in the user's language (from the UI's translations).
/// Until the UI sets them, no notification is sent; set them again when the language changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SetNotificationTextsCommand {
    /// The agent asks to run a tool.
    pub permission: String,
    /// The agent asks the user a question.
    pub question: String,
    /// The agent asks the user to approve its plan.
    pub plan_approval: String,
    /// The agent needs the user for another reason.
    pub waiting: String,
    /// The agent finished a long turn.
    pub finished: String,
}
