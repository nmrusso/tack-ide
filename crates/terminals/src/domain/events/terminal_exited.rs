use crate::domain::model::terminal::TerminalId;
use shared::SessionId;

/// A terminal's process ended (by itself or killed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalExited {
    pub terminal_id: TerminalId,
    pub session_id: SessionId,
    /// Exit code of the process; 1 when it was killed by a signal.
    pub exit_code: u32,
}
