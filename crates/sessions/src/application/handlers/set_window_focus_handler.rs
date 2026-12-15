use std::sync::Arc;

use crate::application::commands::set_window_focus_command::SetWindowFocusCommand;
use crate::application::services::attention_preferences::AttentionPreferences;

/// Remembers whether the app's window has the focus (the active session is only spared OS
/// notifications while it does).
#[derive(Clone)]
pub struct SetWindowFocusHandler {
    preferences: Arc<AttentionPreferences>,
}

impl SetWindowFocusHandler {
    pub(crate) fn new(preferences: Arc<AttentionPreferences>) -> Self {
        Self { preferences }
    }

    pub fn handle(&self, command: SetWindowFocusCommand) {
        self.preferences.set_window_focused(command.focused);
    }
}
