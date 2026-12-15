use std::sync::Arc;

use crate::application::commands::set_notification_texts_command::SetNotificationTextsCommand;
use crate::application::services::attention_preferences::AttentionPreferences;
use crate::domain::types::notification_texts::NotificationTexts;

/// Keeps the OS notification texts the UI sent (in the user's language).
#[derive(Clone)]
pub struct SetNotificationTextsHandler {
    preferences: Arc<AttentionPreferences>,
}

impl SetNotificationTextsHandler {
    pub(crate) fn new(preferences: Arc<AttentionPreferences>) -> Self {
        Self { preferences }
    }

    pub fn handle(&self, command: SetNotificationTextsCommand) {
        self.preferences.set_texts(NotificationTexts {
            permission: command.permission,
            question: command.question,
            plan_approval: command.plan_approval,
            waiting: command.waiting,
            finished: command.finished,
        });
    }
}
