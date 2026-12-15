use serde::Serialize;

use crate::domain::types::workflow_error::WorkflowError;

shared::command_error!(
    /// What a workflow command rejects with, for the UI: `{ kind, message }`.
    WorkflowCommandError,
    WorkflowErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum WorkflowErrorKind {
    /// The request itself is wrong (relative root, a path that leaves the root, a file that is
    /// not the artifact's).
    InvalidInput,
    /// The root is no open project's folder nor a live session's.
    UnknownRoot,
    /// The profile cannot be used as written; the message says why.
    InvalidProfile,
    /// The profile is for a newer version of the app.
    UnsupportedVersion,
    /// Creating a profile where there already is one.
    ProfileAlreadyExists,
    /// The project has no profile (offer the SDD template).
    NoProfile,
    /// No such artifact, or not a task list.
    UnknownArtifact,
    /// The artifact needs a variable (e.g. the ticket) that has no value here.
    UnresolvedVariable,
    /// The file or folder does not exist.
    NotFound,
    /// The file is too large to show.
    TooLarge,
    /// Reading or writing failed.
    Io,
    /// git failed or timed out.
    Git,
    /// The working tree cannot be watched.
    Watch,
    /// No open project has this id.
    UnknownProject,
    /// The repository's own profile wins: edit the file.
    RepoProfileWins,
    /// The app's database only accepts reads.
    StorageReadOnly,
    /// The app's database failed.
    Storage,
    /// The command could not run (an internal error).
    Internal,
}

/// Expected answers, not failures: no profile yet (the UI offers the template), an artifact not written yet, a variable with no value here, a file too large to show.
impl shared::CommandFailureKind for WorkflowErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::NoProfile | Self::NotFound | Self::UnresolvedVariable | Self::TooLarge
        )
    }
}

/// A pure mapping: the message is the error's whole cause chain; the command reports the failure
/// (`ReportCommandFailure`).
impl From<WorkflowError> for WorkflowCommandError {
    fn from(error: WorkflowError) -> Self {
        let kind = match &error {
            WorkflowError::UnknownRoot(_) => WorkflowErrorKind::UnknownRoot,
            WorkflowError::InvalidInput(_) | WorkflowError::PathOutsideRoot(_) => {
                WorkflowErrorKind::InvalidInput
            }
            WorkflowError::InvalidProfile(_) => WorkflowErrorKind::InvalidProfile,
            WorkflowError::UnsupportedVersion { .. } => WorkflowErrorKind::UnsupportedVersion,
            WorkflowError::ProfileAlreadyExists(_) => WorkflowErrorKind::ProfileAlreadyExists,
            WorkflowError::NoProfile => WorkflowErrorKind::NoProfile,
            WorkflowError::UnknownArtifact(_) | WorkflowError::NotATaskList(_) => {
                WorkflowErrorKind::UnknownArtifact
            }
            WorkflowError::UnresolvedVariable { .. } => WorkflowErrorKind::UnresolvedVariable,
            WorkflowError::NotFound(_) => WorkflowErrorKind::NotFound,
            WorkflowError::TooLarge { .. } => WorkflowErrorKind::TooLarge,
            WorkflowError::Io { .. } => WorkflowErrorKind::Io,
            WorkflowError::Git(_) => WorkflowErrorKind::Git,
            WorkflowError::Watch { .. } => WorkflowErrorKind::Watch,
            WorkflowError::UnknownProject(_) => WorkflowErrorKind::UnknownProject,
            WorkflowError::RepoProfileWins(_) => WorkflowErrorKind::RepoProfileWins,
            WorkflowError::StorageReadOnly => WorkflowErrorKind::StorageReadOnly,
            WorkflowError::Storage(_) => WorkflowErrorKind::Storage,
            WorkflowError::Internal(_) => WorkflowErrorKind::Internal,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
