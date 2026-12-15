use std::sync::{Arc, Mutex};

use shared::MutexExt;

use crate::domain::types::agent_notification_texts::AgentNotificationTexts;

/// The notification texts the UI set (none until it does).
#[derive(Clone, Default)]
pub(crate) struct AgentNotificationSettings {
    texts: Arc<Mutex<Option<AgentNotificationTexts>>>,
}

impl AgentNotificationSettings {
    pub(crate) fn set(&self, texts: AgentNotificationTexts) {
        *self.texts.lock_unpoisoned() = Some(texts);
    }

    pub(crate) fn texts(&self) -> Option<AgentNotificationTexts> {
        self.texts.lock_unpoisoned().clone()
    }
}
