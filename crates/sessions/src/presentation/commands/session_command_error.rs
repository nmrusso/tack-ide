use serde::Serialize;

use crate::domain::types::session_error::SessionError;

shared::command_error!(
    /// What a session command rejects with, for the UI: `{ kind, message }`.
    SessionCommandError,
    SessionErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SessionErrorKind {
    /// The request itself is wrong (id format, a session listed twice, a session set without
    /// open sessions of its project).
    InvalidInput,
    /// An extra launch argument repeats a flag the app passes itself (the message names it).
    ReservedLaunchArgument,
    /// The name (of a session or a session set) is empty or blank.
    EmptyName,
    /// The name (of a session or a session set) is longer than 60 characters.
    NameTooLong,
    /// No session (or session set) with that id.
    NotFound,
    /// The project is not open.
    ProjectNotOpen,
    /// The session is closed.
    SessionClosed,
    /// The session is still starting.
    StillStarting,
    /// Its CLI cannot take text now: it is starting, it does not run (exited, failed, nothing
    /// runs it) or its agent waits for an answer to its own prompt (the message says which).
    InputRefused,
    /// The session cannot be restored (the message says why: nothing to restore, no CLI
    /// session id, project folder gone).
    NotRestorable,
    /// Its CLI could not be started, stopped or written to.
    Terminal,
    /// The worktree name chosen is not valid (letters, digits, `-`, `_`, `.`; at most 64).
    InvalidWorktreeName,
    /// A worktree folder or branch with the name chosen exists already.
    WorktreeNameTaken,
    /// `.claude` or `.claude/worktrees` of its project is a link, so no worktree was created. The
    /// message is only the link's path.
    WorktreesFolderLinked,
    /// Its worktree was created outside the project and is left there; there is no session. The
    /// message is only the worktree's folder.
    WorktreeOutsideProject,
    /// Its worktree could not be created (not a git repository, git failed).
    Worktree,
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    StorageReadOnly,
    /// The change could not be saved.
    Storage,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: what the user typed broke a rule, a session still starting, one that cannot be restored.
impl shared::CommandFailureKind for SessionErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::ReservedLaunchArgument
                | Self::EmptyName
                | Self::NameTooLong
                | Self::StillStarting
                | Self::InputRefused
                | Self::NotRestorable
                | Self::InvalidWorktreeName
                | Self::WorktreeNameTaken
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`). The message is the
/// error's whole cause chain (`shared::error_chain`), or the path alone for the kinds that say so.
impl From<SessionError> for SessionCommandError {
    fn from(error: SessionError) -> Self {
        let kind = match &error {
            SessionError::InvalidId(_)
            | SessionError::InvalidLaunchOptions(_)
            | SessionError::DuplicateSession(_)
            | SessionError::EmptySessionSet
            | SessionError::SessionOfAnotherProject { .. }
            | SessionError::ProviderSessionAlreadyBound(_) => SessionErrorKind::InvalidInput,
            SessionError::ReservedLaunchArgument(_) => SessionErrorKind::ReservedLaunchArgument,
            SessionError::EmptyName | SessionError::EmptySessionSetName => {
                SessionErrorKind::EmptyName
            }
            SessionError::NameTooLong { .. } | SessionError::SessionSetNameTooLong { .. } => {
                SessionErrorKind::NameTooLong
            }
            SessionError::SessionNotFound(_) | SessionError::SessionSetNotFound(_) => {
                SessionErrorKind::NotFound
            }
            SessionError::ProjectNotOpen(_) => SessionErrorKind::ProjectNotOpen,
            SessionError::SessionClosed(_) => SessionErrorKind::SessionClosed,
            SessionError::StillStarting(_) => SessionErrorKind::StillStarting,
            SessionError::InputRefused { .. } => SessionErrorKind::InputRefused,
            SessionError::NotRestorable { .. } => SessionErrorKind::NotRestorable,
            SessionError::LaunchFailed { .. }
            | SessionError::StopFailed(_)
            | SessionError::InputFailed(_) => SessionErrorKind::Terminal,
            SessionError::InvalidWorktreeName(_) => SessionErrorKind::InvalidWorktreeName,
            SessionError::WorktreeNameTaken(_) => SessionErrorKind::WorktreeNameTaken,
            SessionError::WorktreesFolderLinked(_) => SessionErrorKind::WorktreesFolderLinked,
            SessionError::WorktreeOutsideProject(_) => SessionErrorKind::WorktreeOutsideProject,
            SessionError::WorktreeFailed(_) => SessionErrorKind::Worktree,
            SessionError::StorageReadOnly => SessionErrorKind::StorageReadOnly,
            SessionError::Storage(_) => SessionErrorKind::Storage,
        };
        let message = match error {
            SessionError::WorktreesFolderLinked(path)
            | SessionError::WorktreeOutsideProject(path) => path,
            other => shared::error_chain(&other),
        };
        Self::new(kind, message)
    }
}
