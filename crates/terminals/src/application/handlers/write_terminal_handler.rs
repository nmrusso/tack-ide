use std::sync::Arc;

use crate::application::commands::write_terminal_command::WriteTerminalCommand;
use crate::application::ports::pty_host::PtyHost;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::domain::types::terminal_error::TerminalError;

/// Sends input to a running terminal.
#[derive(Clone)]
pub struct WriteTerminalHandler {
    terminals: Arc<TerminalLookup>,
    pty_host: Arc<dyn PtyHost>,
}

impl WriteTerminalHandler {
    pub(crate) fn new(terminals: Arc<TerminalLookup>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            terminals,
            pty_host,
        }
    }

    pub fn handle(&self, command: WriteTerminalCommand) -> Result<(), TerminalError> {
        let terminal = self.terminals.find(&command.terminal_id)?;
        terminal.ensure_accepts_input()?;
        self.pty_host
            .write(terminal.id(), command.data.into_bytes())
    }
}
