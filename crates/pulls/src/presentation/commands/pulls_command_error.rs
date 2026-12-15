use serde::Serialize;

use crate::domain::types::pulls_error::PullsError;

shared::command_error!(
    /// What a pulls command rejects with, for the UI: `{ kind, message }`. What GitHub answers is
    /// never a rejection (it is the view's `availability`).
    PullsCommandError,
    PullsErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PullsErrorKind {
    /// The request itself is wrong (a relative path).
    InvalidInput,
    /// The folder is no open project's nor a live session's.
    UnknownRoot,
    /// Git could not say which worktree or branch the folder is on.
    GitFailed,
    /// The command could not run (an internal error).
    Internal,
}

impl shared::CommandFailureKind for PullsErrorKind {
    fn is_expected(&self) -> bool {
        false
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<PullsError> for PullsCommandError {
    fn from(error: PullsError) -> Self {
        let kind = match &error {
            PullsError::RelativePath(_) => PullsErrorKind::InvalidInput,
            PullsError::UnknownRoot(_) => PullsErrorKind::UnknownRoot,
            PullsError::Git(_) => PullsErrorKind::GitFailed,
        };
        Self::new(kind, error.to_string())
    }
}
