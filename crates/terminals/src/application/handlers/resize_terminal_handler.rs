use std::sync::Arc;

use crate::application::commands::resize_terminal_command::ResizeTerminalCommand;
use crate::application::ports::pty_host::PtyHost;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::domain::model::terminal_size::TerminalSize;
use crate::domain::types::terminal_error::TerminalError;

/// Gives a running terminal's PTY its new grid size.
#[derive(Clone)]
pub struct ResizeTerminalHandler {
    terminals: Arc<TerminalLookup>,
    pty_host: Arc<dyn PtyHost>,
}

impl ResizeTerminalHandler {
    pub(crate) fn new(terminals: Arc<TerminalLookup>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            terminals,
            pty_host,
        }
    }

    pub fn handle(&self, command: ResizeTerminalCommand) -> Result<(), TerminalError> {
        let size = TerminalSize::new(command.cols, command.rows)?;
        let terminal = self.terminals.find(&command.terminal_id)?;
        terminal.ensure_resizable()?;
        self.pty_host.resize(terminal.id(), size)
    }
}
