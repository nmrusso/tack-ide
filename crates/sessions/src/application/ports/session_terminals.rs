use std::path::PathBuf;
use std::sync::Arc;

use crate::application::ports::session_output::SessionOutput;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::session_launch::SessionLaunch;
use crate::domain::types::terminal_ref::TerminalRef;

/// Port: runs sessions' CLIs in terminals.
///
/// The adapter plans the provider's command line and starts it in a terminal; the terminal's
/// exit comes back as an event (`TerminalExited`), not through this port.
pub trait SessionTerminals: Send + Sync {
    /// Starts `launch`'s provider CLI in a new terminal, streaming its output to `output`. Blocking
    /// (finds the binary, opens the PTY, forks).
    ///
    /// # Errors
    ///
    /// `LaunchFailed`.
    fn start(
        &self,
        launch: &SessionLaunch,
        output: Arc<dyn SessionOutput>,
    ) -> Result<TerminalRef, SessionError>;

    /// Writes `data` to `terminal`'s process as typed input (in order, after anything written
    /// before).
    ///
    /// # Errors
    ///
    /// `InputFailed` (a terminal that ended, a write the PTY refused).
    fn write(&self, terminal: &TerminalRef, data: &str) -> Result<(), SessionError>;

    /// Ends `terminal`'s process and everything it started. Does not wait for it; a terminal that
    /// is already gone is not an error.
    ///
    /// # Errors
    ///
    /// `StopFailed`.
    fn stop(&self, terminal: &TerminalRef) -> Result<(), SessionError>;

    /// How many bytes `terminal` has printed so far (its output activity; the content is never
    /// looked at). `None` for a terminal it does not know. Cheap: polled.
    fn output_bytes(&self, terminal: &TerminalRef) -> Option<u64>;

    /// The folder `terminal`'s process works in now; `None` when it cannot be told (a
    /// terminal it does not know, one that ended). Cheap: polled.
    fn current_directory(&self, terminal: &TerminalRef) -> Option<PathBuf>;

    /// The pid `terminal`'s process runs as (the leader of its process session); `None` when
    /// it cannot be told (a terminal it does not know, one that ended). Cheap: polled.
    fn process_id(&self, terminal: &TerminalRef) -> Option<u32>;
}
