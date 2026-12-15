use std::sync::Arc;

use crate::application::mappers::terminal_process_view::TerminalProcessView;
use crate::application::ports::pty_host::PtyHost;
use crate::application::queries::list_terminal_processes_query::ListTerminalProcessesQuery;
use crate::domain::model::terminal::Terminal;
use crate::domain::repositories::terminal_repository::TerminalRepository;

/// The running terminals whose process the host can name, with its pid (in no given order).
/// Cheap: other modules may poll it.
#[derive(Clone)]
pub struct ListTerminalProcessesHandler {
    repository: Arc<dyn TerminalRepository>,
    pty_host: Arc<dyn PtyHost>,
}

impl ListTerminalProcessesHandler {
    pub(crate) fn new(repository: Arc<dyn TerminalRepository>, pty_host: Arc<dyn PtyHost>) -> Self {
        Self {
            repository,
            pty_host,
        }
    }

    pub fn handle(&self, _query: ListTerminalProcessesQuery) -> Vec<TerminalProcessView> {
        self.repository
            .all()
            .into_iter()
            .filter(Terminal::is_running)
            .filter_map(|terminal| {
                let pid = self.pty_host.process_id(terminal.id())?;
                Some(TerminalProcessView {
                    terminal_id: terminal.id().to_string(),
                    session_id: terminal.session_id().to_string(),
                    pid,
                })
            })
            .collect()
    }
}
