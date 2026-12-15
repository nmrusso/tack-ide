use std::path::PathBuf;
use std::sync::Arc;

use crate::application::ports::pty_host::PtyHost;
use crate::application::queries::find_terminal_directory_query::FindTerminalDirectoryQuery;
use crate::application::services::terminal_lookup::TerminalLookup;
use crate::domain::types::terminal_error::TerminalError;

/// The folder a terminal's process works in now; `None` when the host cannot tell (it ended,
/// or the platform does not say). Cheap: other modules may poll it.
#[derive(Clone)]
pub struct FindTerminalDirectoryHandler {
    terminals: Arc<TerminalLookup>,
    pty_host: Arc<dyn PtyHost>,
}

impl FindTerminalDirectoryHandler {
    pub(crate) fn new(terminals: Arc<TerminalLookup>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            terminals,
            pty_host,
        }
    }

    pub fn handle(
        &self,
        query: FindTerminalDirectoryQuery,
    ) -> Result<Option<PathBuf>, TerminalError> {
        let Some(terminal) = self.terminals.find_running(&query.terminal_id)? else {
            return Ok(None);
        };
        Ok(self.pty_host.current_directory(terminal.id()))
    }
}
