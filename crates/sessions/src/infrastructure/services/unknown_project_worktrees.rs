use std::path::{Path, PathBuf};

use projects::{ProjectId, WorktreeName, WorktreeSettings};

use crate::application::ports::project_worktrees::ProjectWorktrees;
use crate::domain::types::session_error::SessionError;
use crate::domain::types::worktree_kind::WorktreeKind;

/// `ProjectWorktrees` that knows no worktree and creates none (every project is taken to be
/// outside git) (sessions built without the Project module: the persistence and application
/// tests that do not need worktrees).
pub(crate) struct UnknownProjectWorktrees;

impl ProjectWorktrees for UnknownProjectWorktrees {
    fn worktree_containing(&self, _project_id: ProjectId, _paths: &[PathBuf]) -> Option<PathBuf> {
        None
    }

    fn kind_of(&self, _project_id: ProjectId, _worktree: &Path) -> WorktreeKind {
        WorktreeKind::Main
    }

    fn settings(&self, _project_id: ProjectId) -> Option<WorktreeSettings> {
        None
    }

    fn create(
        &self,
        _project_id: ProjectId,
        _name: &WorktreeName,
    ) -> Result<Option<PathBuf>, SessionError> {
        Ok(None)
    }
}
