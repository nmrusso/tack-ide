/// A running terminal's process: the terminal, the session that owns it and the pid it started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalProcess {
    pub terminal_id: String,
    pub session_id: String,
    pub pid: u32,
}
