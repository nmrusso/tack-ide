use serde::Deserialize;

/// Tell a terminal's PTY its new grid size.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResizeTerminalCommand {
    pub terminal_id: String,
    pub cols: u16,
    pub rows: u16,
}
