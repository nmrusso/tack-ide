use sessions::ListSessionProcessesQuery;
use sessions::wiring::SessionHandlers;
use terminals::ListTerminalProcessesQuery;
use terminals::wiring::TerminalHandlers;

use crate::application::ports::resource_owners::ResourceOwners;
use crate::domain::types::session_process::SessionProcess;
use crate::domain::types::terminal_process::TerminalProcess;

/// `ResourceOwners` on the Session module's `ListSessionProcesses` and the Terminal module's
/// `ListTerminalProcesses` (their contracts only).
pub(crate) struct ModuleResourceOwners {
    sessions: SessionHandlers,
    terminals: TerminalHandlers,
}

impl ModuleResourceOwners {
    pub(crate) fn new(sessions: SessionHandlers, terminals: TerminalHandlers) -> Self {
        Self {
            sessions,
            terminals,
        }
    }
}

impl ResourceOwners for ModuleResourceOwners {
    fn sessions(&self) -> Vec<SessionProcess> {
        self.sessions
            .list_session_processes
            .handle(ListSessionProcessesQuery {})
            .into_iter()
            .map(|session| SessionProcess {
                session_id: session.session_id,
                name: session.name,
                provider: session.provider,
                project_name: session.project_name,
                pid: session.pid,
            })
            .collect()
    }

    fn terminals(&self) -> Vec<TerminalProcess> {
        self.terminals
            .list_terminal_processes
            .handle(ListTerminalProcessesQuery {})
            .into_iter()
            .map(|terminal| TerminalProcess {
                terminal_id: terminal.terminal_id,
                session_id: terminal.session_id,
                pid: terminal.pid,
            })
            .collect()
    }
}
