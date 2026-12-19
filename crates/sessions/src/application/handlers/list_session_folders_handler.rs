use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::application::ports::project_roots::ProjectRoots;
use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::application::queries::list_session_folders_query::ListSessionFoldersQuery;
use crate::application::services::session_changes::SessionChanges;
use crate::domain::model::session::Session;

/// The folders the open sessions work in, each once; not those of sessions awaiting a restore.
/// For the app's allow-list of the roots the UI may ask about. A session's launch folder always
/// counts (the app chose it); the folder its CLI went to only when it is inside its project's
/// root or one of its project's worktrees (as last listed), so a CLI that wanders off (`cd ~`)
/// does not open the rest of the disk to the UI. In memory, no git.
#[derive(Clone)]
pub struct ListSessionFoldersHandler {
    changes: SessionChanges,
    projects: Arc<dyn ProjectRoots>,
    worktrees: Arc<dyn ProjectWorktrees>,
}

impl ListSessionFoldersHandler {
    pub(crate) fn new(
        changes: SessionChanges,
        projects: Arc<dyn ProjectRoots>,
        worktrees: Arc<dyn ProjectWorktrees>,
    ) -> Self {
        Self {
            changes,
            projects,
            worktrees,
        }
    }

    pub fn handle(&self, _query: ListSessionFoldersQuery) -> Vec<PathBuf> {
        let mut folders = BTreeSet::new();
        for session in self.changes.open_sessions() {
            // A suspended session (its project closed) works nowhere until it is restored.
            if session.is_awaiting_restore() {
                continue;
            }
            folders.insert(session.cwd().to_path_buf());
            let current = session.current_cwd();
            if self.is_in_its_project(&session, current) {
                folders.insert(current.to_path_buf());
            }
        }
        folders.into_iter().collect()
    }

    /// Whether `folder` is inside `session`'s project root or one of its project's worktrees.
    fn is_in_its_project(&self, session: &Session, folder: &Path) -> bool {
        let in_root = self
            .projects
            .open_project_root(session.project_id())
            .is_some_and(|root| shared::is_within(folder, &root));
        in_root
            || self
                .worktrees
                .worktree_containing(session.project_id(), &[folder.to_path_buf()])
                .is_some()
    }
}
