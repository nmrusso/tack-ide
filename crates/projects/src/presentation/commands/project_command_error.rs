use serde::Serialize;

use crate::domain::types::project_error::ProjectError;

shared::command_error!(
    /// What a project command rejects with, for the UI: `{ kind, message }`.
    ProjectCommandError,
    ProjectErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ProjectErrorKind {
    /// The command's background task failed (a bug, not the request).
    Internal,
    /// The request itself is wrong (relative path, id format, worktree name or template).
    InvalidInput,
    /// The folder does not exist.
    PathNotFound,
    /// The path is not a folder.
    NotADirectory,
    /// The folder exists but cannot be read.
    Inaccessible,
    /// No project with that id.
    NotFound,
    /// The project's folder is not in a git repository (no worktrees there).
    NotAGitRepository,
    /// A worktree folder or a branch with that name exists already.
    WorktreeNameTaken,
    /// `.claude` or `.claude/worktrees` is a link, so nothing was created. The message is only
    /// the link's path.
    WorktreesFolderLinked,
    /// The worktree was created outside the project, and is left there. The message is only its
    /// folder.
    WorktreeOutsideProject,
    /// Git refused or failed.
    Git,
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    StorageReadOnly,
    /// The change could not be saved.
    Storage,
}

/// Expected answers, not failures: a recent project whose folder is gone, a project outside git, a worktree name taken.
impl shared::CommandFailureKind for ProjectErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::PathNotFound | Self::NotAGitRepository | Self::WorktreeNameTaken
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<ProjectError> for ProjectCommandError {
    fn from(error: ProjectError) -> Self {
        let kind = match &error {
            ProjectError::RelativePath(_)
            | ProjectError::InvalidId(_)
            | ProjectError::InvalidWorktreeName(_)
            | ProjectError::InvalidNameTemplate(_)
            | ProjectError::UnknownWorktreeMode(_) => ProjectErrorKind::InvalidInput,
            ProjectError::NotAGitRepository(_) => ProjectErrorKind::NotAGitRepository,
            ProjectError::WorktreeNameTaken(_) => ProjectErrorKind::WorktreeNameTaken,
            ProjectError::WorktreesFolderLinked(_) => ProjectErrorKind::WorktreesFolderLinked,
            ProjectError::WorktreeOutsideProject(_) => ProjectErrorKind::WorktreeOutsideProject,
            ProjectError::Git(_) => ProjectErrorKind::Git,
            ProjectError::PathNotFound(_) => ProjectErrorKind::PathNotFound,
            ProjectError::NotADirectory(_) => ProjectErrorKind::NotADirectory,
            ProjectError::Inaccessible { .. } => ProjectErrorKind::Inaccessible,
            ProjectError::ProjectNotFound(_) => ProjectErrorKind::NotFound,
            ProjectError::StorageReadOnly => ProjectErrorKind::StorageReadOnly,
            ProjectError::Storage(_) => ProjectErrorKind::Storage,
        };
        let message = match error {
            ProjectError::WorktreesFolderLinked(path)
            | ProjectError::WorktreeOutsideProject(path) => path,
            other => other.to_string(),
        };
        Self::new(kind, message)
    }
}
