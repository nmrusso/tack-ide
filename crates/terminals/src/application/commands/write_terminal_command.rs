use serde::Deserialize;

/// Send input (keystrokes, pasted text) to a terminal's process.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteTerminalCommand {
    pub terminal_id: String,
    pub data: String,
}
