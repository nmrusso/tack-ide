use crate::application::commands::set_agent_notification_texts_command::SetAgentNotificationTextsCommand;
use crate::application::services::agent_notification_settings::AgentNotificationSettings;
use crate::domain::types::agent_notification_texts::AgentNotificationTexts;

/// Keeps the notification texts the UI sends (it sends them again when the language changes).
#[derive(Clone)]
pub struct SetAgentNotificationTextsHandler {
    settings: AgentNotificationSettings,
}

impl SetAgentNotificationTextsHandler {
    pub(crate) fn new(settings: AgentNotificationSettings) -> Self {
        Self { settings }
    }

    pub fn handle(&self, command: SetAgentNotificationTextsCommand) {
        self.settings.set(AgentNotificationTexts {
            silent: command.silent,
        });
    }
}
