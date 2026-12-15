use crate::domain::model::terminal::TerminalId;

/// Port: told once when a spawned PTY process ends, with its exit code (1 if killed by a signal).
pub trait PtyExitListener: Send + Sync {
    fn exited(&self, terminal_id: TerminalId, exit_code: u32);
}
