use std::sync::Arc;

use crate::application::commands::kill_terminal_command::KillTerminalCommand;
use crate::application::ports::pty_host::PtyHost;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::domain::types::terminal_error::TerminalError;

/// Ends a terminal's process tree. The exit is recorded (and `TerminalExited` published) when
/// the host reports it.
#[derive(Clone)]
pub struct KillTerminalHandler {
    terminals: Arc<TerminalLookup>,
    pty_host: Arc<dyn PtyHost>,
}

impl KillTerminalHandler {
    pub(crate) fn new(terminals: Arc<TerminalLookup>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            terminals,
            pty_host,
        }
    }

    pub fn handle(&self, command: KillTerminalCommand) -> Result<(), TerminalError> {
        // A terminal whose process already exited has nothing left to end.
        let Some(terminal) = self.terminals.find_running(&command.terminal_id)? else {
            return Ok(());
        };
        self.pty_host.kill(terminal.id())
    }
}
