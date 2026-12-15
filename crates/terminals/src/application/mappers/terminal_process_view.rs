/// A running terminal's process, for other modules: its terminal, the session that owns it and
/// the pid of the process it started (its process session's leader).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalProcessView {
    pub terminal_id: String,
    pub session_id: String,
    pub pid: u32,
}
