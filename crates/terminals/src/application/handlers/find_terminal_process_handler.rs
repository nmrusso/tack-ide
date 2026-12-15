use std::sync::Arc;

use crate::application::ports::pty_host::PtyHost;
use crate::application::queries::find_terminal_process_query::FindTerminalProcessQuery;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::domain::types::terminal_error::TerminalError;

/// The pid of the process a terminal started; `None` when the host cannot tell (it ended, or
/// the platform does not say). Cheap: other modules may poll it.
#[derive(Clone)]
pub struct FindTerminalProcessHandler {
    terminals: Arc<TerminalLookup>,
    pty_host: Arc<dyn PtyHost>,
}

impl FindTerminalProcessHandler {
    pub(crate) fn new(terminals: Arc<TerminalLookup>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            terminals,
            pty_host,
        }
    }

    pub fn handle(&self, query: FindTerminalProcessQuery) -> Result<Option<u32>, TerminalError> {
        let Some(terminal) = self.terminals.find_running(&query.terminal_id)? else {
            return Ok(None);
        };
        Ok(self.pty_host.process_id(terminal.id()))
    }
}
