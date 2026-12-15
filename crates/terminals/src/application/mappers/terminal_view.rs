use serde::Serialize;

use crate::application::mappers::terminal_status_view::TerminalStatusView;
use crate::domain::model::terminal::Terminal;

/// A terminal as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TerminalView {
    pub id: String,
    pub session_id: String,
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
    pub status: TerminalStatusView,
}

impl From<&Terminal> for TerminalView {
    fn from(terminal: &Terminal) -> Self {
        Self {
            id: terminal.id().to_string(),
            session_id: terminal.session_id().to_string(),
            cwd: terminal.cwd().as_path().display().to_string(),
            cols: terminal.size().cols(),
            rows: terminal.size().rows(),
            status: terminal.status().into(),
        }
    }
}
