use std::sync::Arc;

use crate::application::mappers::session_process_view::SessionProcessView;
use crate::application::ports::project_roots::ProjectRoots;
use crate::application::ports::session_terminals::SessionTerminals;
use crate::application::queries::list_session_processes_query::ListSessionProcessesQuery;
use crate::application::services::session_changes::SessionChanges;

/// The open sessions in tab order, each with its project's name and the pid its CLI runs as.
/// Cheap (lookups in memory): other modules may poll it.
#[derive(Clone)]
pub struct ListSessionProcessesHandler {
    changes: SessionChanges,
    terminals: Arc<dyn SessionTerminals>,
    projects: Arc<dyn ProjectRoots>,
}

impl ListSessionProcessesHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        terminals: Arc<dyn SessionTerminals>,
        projects: Arc<dyn ProjectRoots>,
    ) -> Self {
        Self {
            changes,
            terminals,
            projects,
        }
    }

    pub fn handle(&self, _query: ListSessionProcessesQuery) -> Vec<SessionProcessView> {
        self.changes
            .open_sessions()
            .iter()
            .map(|session| {
                let project_name = self
                    .projects
                    .project(session.project_id())
                    .map(|project| project.name);
                let pid = session
                    .live_terminal()
                    .and_then(|terminal| self.terminals.process_id(terminal));
                SessionProcessView::new(session, project_name, pid)
            })
            .collect()
    }
}
