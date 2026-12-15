use std::sync::Arc;

use crate::application::commands::kill_all_terminals_command::KillAllTerminalsCommand;
use crate::application::ports::pty_host::PtyHost;

/// Ends every PTY process tree; blocks until they are gone (the app is about to exit). A second
/// call finds nothing left to kill.
#[derive(Clone)]
pub struct KillAllTerminalsHandler {
    pty_host: Arc<dyn PtyHost>,
}

impl KillAllTerminalsHandler {
    pub(crate) fn new(pty_host: Arc<dyn PtyHost>) -> Self {
        Self { pty_host }
    }

    /// Returns how many terminals were ended.
    pub fn handle(&self, _command: KillAllTerminalsCommand) -> usize {
        let killed = self.pty_host.kill_all();
        tracing::info!(killed, "all terminals killed");
        killed
    }
}
