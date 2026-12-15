use std::path::{Path, PathBuf};

use projects::{ProjectId, WorktreeName, WorktreeSettings};

use crate::domain::types::session_error::SessionError;
use crate::domain::types::worktree_kind::WorktreeKind;

/// Port: the worktrees of the projects sessions belong to (the adapter uses the Project
/// module's contract).
pub trait ProjectWorktrees: Send + Sync {
    /// The worktree of `project_id` (as last listed, the main one included) containing the
    /// most recent of `paths` (in the order the work touched them) that is in one; `None` when
    /// none is, or for a project outside git or unknown. Cheap: called for every move of a
    /// session.
    fn worktree_containing(&self, project_id: ProjectId, paths: &[PathBuf]) -> Option<PathBuf>;

    /// Whether `worktree` (one `worktree_containing` answered) is the repository's own checkout
    /// or a linked worktree. Cheap, like `worktree_containing`.
    fn kind_of(&self, project_id: ProjectId, worktree: &Path) -> WorktreeKind;

    /// Whether new sessions of `project_id` get a worktree and how it is named; `None` for a
    /// project the app does not know.
    fn settings(&self, project_id: ProjectId) -> Option<WorktreeSettings>;

    /// Creates `<root>/.claude/worktrees/<name>` on a new branch `name`; returns its folder, or
    /// `None` when the project's folder is not in a git repository (nothing created). Blocking
    /// (git).
    ///
    /// # Errors
    ///
    /// `WorktreeNameTaken` or `WorktreesFolderLinked` (nothing created), `WorktreeOutsideProject`
    /// (created there, and left) or `WorktreeFailed`.
    fn create(
        &self,
        project_id: ProjectId,
        name: &WorktreeName,
    ) -> Result<Option<PathBuf>, SessionError>;
}
