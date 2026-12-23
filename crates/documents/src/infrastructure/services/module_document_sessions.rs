use std::path::PathBuf;

use agents::FindSessionAgentsQuery;
use agents::wiring::AgentHandlers;
use projects::ProjectId;
use providers::ProviderKindView;
use sessions::wiring::SessionHandlers;
use sessions::{
    IsSessionGoneQuery, ListOpenSessionsQuery, SessionId, SessionStatusView, SessionView,
};

use crate::application::ports::document_sessions::DocumentSessions;
use crate::domain::types::document_session::DocumentSession;

/// `DocumentSessions` on the Session and Agents modules' contracts.
pub(crate) struct ModuleDocumentSessions {
    sessions: SessionHandlers,
    agents: AgentHandlers,
}

impl ModuleDocumentSessions {
    pub(crate) fn new(sessions: SessionHandlers, agents: AgentHandlers) -> Self {
        Self { sessions, agents }
    }

    fn open(&self, session_id: SessionId) -> Option<SessionView> {
        let id = session_id.to_string();
        self.sessions
            .list_open_sessions
            .handle(ListOpenSessionsQuery {})
            .into_iter()
            .find(|session| session.id == id)
    }
}

impl DocumentSessions for ModuleDocumentSessions {
    fn find(&self, session_id: SessionId) -> Option<DocumentSession> {
        let session = self.open(session_id)?;
        let project_id = ProjectId::parse(&session.project_id).ok()?;
        let folders: Vec<PathBuf> = session
            .active_worktree
            .into_iter()
            .chain([session.cwd])
            .map(PathBuf::from)
            .collect();
        let is_followed =
            matches!(session.provider, ProviderKindView::Codex) && runs(&session.status);
        Some(DocumentSession {
            project_id,
            followed_folder: is_followed.then(|| folders.first().cloned()).flatten(),
            working: matches!(session.status, SessionStatusView::Working),
            folders,
        })
    }

    fn subagent_folder(&self, session_id: SessionId, agent_id: &str) -> Option<PathBuf> {
        self.agents
            .find_session_agents
            .handle(FindSessionAgentsQuery { session_id })
            .into_iter()
            .find(|run| run.id == agent_id)?
            .active_worktree
            .map(PathBuf::from)
    }

    fn is_kept(&self, session_id: SessionId, project_id: ProjectId) -> bool {
        !self.sessions.is_session_gone.handle(IsSessionGoneQuery {
            session_id,
            project_id,
        })
    }
}

/// Its CLI runs.
fn runs(status: &SessionStatusView) -> bool {
    match status {
        SessionStatusView::Running
        | SessionStatusView::Working
        | SessionStatusView::Waiting { .. }
        | SessionStatusView::Idle => true,
        SessionStatusView::Starting
        | SessionStatusView::Exited { .. }
        | SessionStatusView::Failed { .. }
        | SessionStatusView::Interrupted => false,
    }
}
