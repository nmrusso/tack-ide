use agents::SetAgentNotificationTextsCommand;
use agents::wiring::AgentHandlers;
use serde::Deserialize;
use sessions::SetNotificationTextsCommand;
use sessions::wiring::SessionHandlers;
use tauri::State;

/// The texts of every OS notification the app shows, in the user's language (from the UI's
/// translations). Until the UI sets them, no notification is sent; set them again when the
/// language changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AppNotificationTexts {
    /// A session's agent asks to run a tool.
    pub permission: String,
    /// A session's agent asks the user a question.
    pub question: String,
    /// A session's agent asks the user to approve its plan.
    pub plan_approval: String,
    /// A session's agent needs the user for another reason.
    pub waiting: String,
    /// A session's agent finished a long turn.
    pub finished: String,
    /// A subagent went silent; `{minutes}` is replaced by how long.
    pub silent_agent: String,
}

/// Gives the app the OS notification texts in the user's language (call at startup and when the
/// language changes): the sessions' and the subagents'. Without them no notification is shown.
#[tauri::command]
pub fn set_notification_texts(
    sessions: State<'_, SessionHandlers>,
    agents: State<'_, AgentHandlers>,
    command: AppNotificationTexts,
) {
    sessions
        .set_notification_texts
        .handle(SetNotificationTextsCommand {
            permission: command.permission,
            question: command.question,
            plan_approval: command.plan_approval,
            waiting: command.waiting,
            finished: command.finished,
        });
    agents
        .set_agent_notification_texts
        .handle(SetAgentNotificationTextsCommand {
            silent: command.silent_agent,
        });
}
