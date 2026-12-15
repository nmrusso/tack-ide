use std::sync::Arc;

use crate::application::ports::run_output::RunOutput;
use crate::domain::types::run_error::RunError;
use crate::domain::types::run_launch::RunLaunch;
use crate::domain::types::terminal_ref::TerminalRef;

/// Port: the plain terminals runs run in (the Terminal module, through its contract). The
/// exit of a run's terminal comes back as the Terminal module's `TerminalExited`.
pub trait RunTerminals: Send + Sync {
    /// Starts `launch` in a new terminal whose output goes to `output`. Blocking (fork/exec).
    ///
    /// # Errors
    ///
    /// `Terminal` when the terminal cannot be started.
    fn spawn(
        &self,
        launch: &RunLaunch,
        output: Arc<dyn RunOutput>,
    ) -> Result<TerminalRef, RunError>;

    /// Ends the terminal's whole process group (hang-up, then a forced kill after a grace
    /// period); returns without waiting for it.
    ///
    /// # Errors
    ///
    /// `Terminal` when the terminal cannot be signalled.
    fn kill(&self, terminal: &TerminalRef) -> Result<(), RunError>;
}
