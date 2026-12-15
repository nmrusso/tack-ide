use serde::Serialize;

use crate::domain::types::changes_error::ChangesError;

shared::command_error!(
    /// What a changes command rejects with, for the UI: `{ kind, message }`.
    ChangesCommandError,
    ChangesErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ChangesErrorKind {
    /// The request itself is wrong (relative directory, path, branch or revision format).
    InvalidInput,
    /// The folder is no open project's nor a live session's.
    UnknownRoot,
    /// The folder is not inside a git repository: there is nothing to compare.
    NotAGitRepository,
    /// The folder, revision, base branch or worktree does not exist.
    NotFound,
    /// The folder or file exists but cannot be read (or a path leaves the worktree).
    Inaccessible,
    /// `git` is not installed or cannot be started.
    GitUnavailable,
    /// `git` did not answer in time.
    TimedOut,
    /// `git` failed.
    GitFailed,
    /// The folder is not trusted, and this read needs it to be (an object missing from a partial
    /// clone is only fetched in a trusted folder). Trusting the folder is the way out; no other
    /// failure has this kind.
    NeedsTrust,
    /// The command could not run (an internal error).
    Internal,
}

/// Expected answers, not failures: a folder outside git, a file or base branch that is not there (one
/// side of a diff), a read the app refuses until the folder is trusted.
impl shared::CommandFailureKind for ChangesErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::NotAGitRepository | Self::NotFound | Self::NeedsTrust
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<ChangesError> for ChangesCommandError {
    fn from(error: ChangesError) -> Self {
        let kind = match &error {
            ChangesError::UnknownRoot(_) => ChangesErrorKind::UnknownRoot,
            ChangesError::RelativePath(_)
            | ChangesError::InvalidPath { .. }
            | ChangesError::InvalidBranchName(_)
            | ChangesError::InvalidRevision(_) => ChangesErrorKind::InvalidInput,
            ChangesError::NotAGitRepository(_) => ChangesErrorKind::NotAGitRepository,
            ChangesError::DirectoryNotFound(_)
            | ChangesError::RevisionNotFound(_)
            | ChangesError::BaseBranchNotFound(_)
            | ChangesError::WorktreeNotFound(_) => ChangesErrorKind::NotFound,
            ChangesError::PathOutsideWorktree(_)
            | ChangesError::Inaccessible { .. }
            | ChangesError::Watch { .. } => ChangesErrorKind::Inaccessible,
            ChangesError::GitUnavailable(_) => ChangesErrorKind::GitUnavailable,
            ChangesError::GitTimedOut { .. } => ChangesErrorKind::TimedOut,
            ChangesError::GitFailed { .. } => ChangesErrorKind::GitFailed,
            ChangesError::NeedsTrust { .. } | ChangesError::WorktreeNotTrusted(_) => {
                ChangesErrorKind::NeedsTrust
            }
        };
        Self::new(kind, error.to_string())
    }
}
