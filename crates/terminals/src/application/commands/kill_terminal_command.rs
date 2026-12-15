use serde::Deserialize;

/// End a terminal's process and everything it started.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct KillTerminalCommand {
    pub terminal_id: String,
}
