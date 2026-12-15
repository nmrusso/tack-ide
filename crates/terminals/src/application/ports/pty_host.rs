use std::path::PathBuf;
use std::sync::Arc;

use crate::application::ports::pty_exit_listener::PtyExitListener;
use crate::application::ports::terminal_output::TerminalOutput;
use crate::domain::model::terminal::{Terminal, TerminalId};
use crate::domain::model::terminal_size::TerminalSize;
use crate::domain::types::terminal_error::TerminalError;

/// Port: runs terminal processes in pseudo-terminals.
///
/// None of these calls blocks on the process: output is pushed to `output` from a reader
/// thread, input is queued to a writer thread and the exit is reported to `exits`.
pub trait PtyHost: Send + Sync {
    /// Starts `terminal`'s process in its working directory. Its environment is the host's base
    /// environment, plus the launch's own variables, plus `TACK_SESSION_ID` (its session) and
    /// `TERM=xterm-256color`.
    ///
    /// # Errors
    ///
    /// A `TerminalError` when the PTY cannot be opened or the process cannot be started.
    fn spawn(
        &self,
        terminal: &Terminal,
        output: Arc<dyn TerminalOutput>,
        exits: Arc<dyn PtyExitListener>,
    ) -> Result<(), TerminalError>;

    /// Queues `bytes` as input to the process.
    ///
    /// # Errors
    ///
    /// `NotRunning` when the terminal is gone.
    fn write(&self, terminal_id: TerminalId, bytes: Vec<u8>) -> Result<(), TerminalError>;

    /// Gives the PTY a new grid size (the process gets `SIGWINCH`).
    ///
    /// # Errors
    ///
    /// `NotRunning` when the terminal is gone; a `TerminalError` when the PTY refuses the size.
    fn resize(&self, terminal_id: TerminalId, size: TerminalSize) -> Result<(), TerminalError>;

    /// Ends the process and everything it started (its whole session): hang-up first, then a
    /// forced kill after a short grace period. Returns without waiting for the grace period.
    ///
    /// # Errors
    ///
    /// A `TerminalError` when the process cannot be signalled.
    fn kill(&self, terminal_id: TerminalId) -> Result<(), TerminalError>;

    /// The folder `terminal_id`'s process works in now (it may have changed it since it
    /// started); `None` when it is not running or the platform does not say.
    fn current_directory(&self, terminal_id: TerminalId) -> Option<PathBuf>;

    /// The pid of the process `terminal_id` started (the leader of its process session);
    /// `None` when it is not running or the host does not know it.
    fn process_id(&self, terminal_id: TerminalId) -> Option<u32>;

    /// Ends every process this host started, like `kill`, but **waits** until they are gone
    /// (bounded by the grace period). Used when the app exits. Returns how many it ended.
    fn kill_all(&self) -> usize;
}
