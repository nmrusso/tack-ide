use serde::{Deserialize, Serialize};

use crate::domain::events::terminal_exited::TerminalExited;

/// `TerminalExited` as a typed Tauri event for the UI.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
pub struct TerminalExitedEvent {
    pub terminal_id: String,
    pub session_id: String,
    pub exit_code: u32,
}

impl From<TerminalExited> for TerminalExitedEvent {
    fn from(event: TerminalExited) -> Self {
        Self {
            terminal_id: event.terminal_id.to_string(),
            session_id: event.session_id.to_string(),
            exit_code: event.exit_code,
        }
    }
}
