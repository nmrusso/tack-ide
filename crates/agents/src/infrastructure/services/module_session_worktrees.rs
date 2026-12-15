use std::path::PathBuf;

use projects::FindContainingWorktreeQuery;
use projects::wiring::ProjectHandlers;
use sessions::FindSessionProjectQuery;
use sessions::wiring::SessionHandlers;
use shared::SessionId;

use crate::application::ports::session_worktrees::SessionWorktrees;

/// `SessionWorktrees` on the Session and Project modules, through their contracts: the session's
/// project from `FindSessionProject` (a lookup by id), the worktree from
/// `FindContainingWorktree` (over the last listing, kept fresh by the Project module's watcher).
pub(crate) struct ModuleSessionWorktrees {
    sessions: SessionHandlers,
    projects: ProjectHandlers,
}

impl ModuleSessionWorktrees {
    pub(crate) fn new(sessions: SessionHandlers, projects: ProjectHandlers) -> Self {
        Self { sessions, projects }
    }
}

impl SessionWorktrees for ModuleSessionWorktrees {
    fn worktree_containing(&self, session_id: SessionId, paths: &[PathBuf]) -> Option<PathBuf> {
        let project_id = self
            .sessions
            .find_session_project
            .handle(FindSessionProjectQuery { session_id })?;
        self.projects
            .find_containing_worktree
            .handle(FindContainingWorktreeQuery {
                project_id,
                paths: paths.to_vec(),
            })
    }
}
