use crate::domain::types::session_process::SessionProcess;
use crate::domain::types::terminal_process::TerminalProcess;

/// Port: whose processes are measured (the Session and Terminal modules).
pub trait ResourceOwners: Send + Sync {
    /// The open sessions in tab order, each with the pid its CLI runs as.
    fn sessions(&self) -> Vec<SessionProcess>;

    /// Every running terminal with the pid it started (sessions' CLIs' included).
    fn terminals(&self) -> Vec<TerminalProcess>;
}
