use std::sync::Arc;

use crate::application::commands::set_active_session_command::SetActiveSessionCommand;
use crate::application::services::attention_preferences::AttentionPreferences;
use crate::application::validations::ids::session_id;
use crate::domain::types::session_error::SessionError;

/// Remembers the session the user is looking at (it gets no OS notifications).
#[derive(Clone)]
pub struct SetActiveSessionHandler {
    preferences: Arc<AttentionPreferences>,
}

impl SetActiveSessionHandler {
    pub(crate) fn new(preferences: Arc<AttentionPreferences>) -> Self {
        Self { preferences }
    }

    pub fn handle(&self, command: SetActiveSessionCommand) -> Result<(), SessionError> {
        let active = command.session_id.as_deref().map(session_id).transpose()?;
        self.preferences.set_active(active);
        Ok(())
    }
}
