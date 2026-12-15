use serde::Serialize;

use crate::domain::types::run_error::RunError;

shared::command_error!(
    /// What a runs or preview command rejects with, for the UI: `{ kind, message }`.
    RunCommandError,
    RunErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum RunErrorKind {
    /// The request itself is wrong (an id, a path).
    InvalidInput,
    /// A run configuration field breaks its rule (the message says which).
    InvalidConfiguration,
    ConfigurationNotFound,
    /// A detected configuration with no saved change cannot be deleted.
    DetectedConfiguration,
    RunNotFound,
    /// The configuration already runs in that worktree.
    AlreadyRunning,
    /// The run is not running (stop).
    NotRunning,
    /// A restart of the run is in flight: start, restart and stop are refused until it ends.
    Restarting,
    /// The run is live: stop it before forgetting it.
    StillRunning,
    /// No free port for the run.
    NoFreePort,
    /// Starting or stopping its terminal failed.
    Terminal,
    /// The preview cannot show that URL (not on this computer, or the app itself).
    UrlRefused,
    PreviewNotFound,
    /// The preview's webview failed (open, navigate, capture).
    Preview,
    /// A pick the page sent is not one, or came while not picking.
    InvalidPick,
    /// A path that is not a snapshot the app saved.
    NotASnapshot,
    /// No annotation to send.
    NothingToSend,
    /// A note longer than allowed.
    NoteTooLong,
    SessionNotFound,
    /// The session cannot take the message now (the message says why).
    SessionUnavailable,
    /// Writing the message to the session's terminal failed.
    SendFailed,
    /// A snapshot or profile file could not be written or read.
    Files,
    /// The database only accepts reads: nothing can be saved on this run.
    StorageReadOnly,
    Storage,
    /// A background task broke.
    Internal,
}

/// Expected answers, not failures: a rule the user broke, a state that refuses the action.
impl shared::CommandFailureKind for RunErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::InvalidConfiguration
                | Self::DetectedConfiguration
                | Self::AlreadyRunning
                | Self::NotRunning
                | Self::Restarting
                | Self::StillRunning
                | Self::UrlRefused
                | Self::NothingToSend
                | Self::NoteTooLong
                | Self::SessionUnavailable
        )
    }
}

/// A pure mapping: the message is the error's whole cause chain; the command reports the failure
/// (`ReportCommandFailure`).
impl From<RunError> for RunCommandError {
    fn from(error: RunError) -> Self {
        let kind = match &error {
            RunError::InvalidId(_) | RunError::InvalidWorktree(_) => RunErrorKind::InvalidInput,
            RunError::InvalidConfiguration(_) => RunErrorKind::InvalidConfiguration,
            RunError::ConfigurationNotFound(_) => RunErrorKind::ConfigurationNotFound,
            RunError::DetectedConfiguration(_) => RunErrorKind::DetectedConfiguration,
            RunError::RunNotFound(_) => RunErrorKind::RunNotFound,
            RunError::AlreadyRunning { .. } => RunErrorKind::AlreadyRunning,
            RunError::NotRunning(_) => RunErrorKind::NotRunning,
            RunError::Restarting(_) => RunErrorKind::Restarting,
            RunError::StillRunning(_) => RunErrorKind::StillRunning,
            RunError::NoFreePort(_) => RunErrorKind::NoFreePort,
            RunError::Terminal(_) => RunErrorKind::Terminal,
            RunError::UrlRefused { .. } => RunErrorKind::UrlRefused,
            RunError::PreviewNotFound(_) => RunErrorKind::PreviewNotFound,
            RunError::Preview(_) => RunErrorKind::Preview,
            RunError::InvalidPick(_) => RunErrorKind::InvalidPick,
            RunError::NotASnapshot(_) => RunErrorKind::NotASnapshot,
            RunError::NothingToSend => RunErrorKind::NothingToSend,
            RunError::NoteTooLong { .. } => RunErrorKind::NoteTooLong,
            RunError::SessionNotFound(_) => RunErrorKind::SessionNotFound,
            RunError::SessionUnavailable(_) => RunErrorKind::SessionUnavailable,
            RunError::SendFailed(_) => RunErrorKind::SendFailed,
            RunError::Files(_) => RunErrorKind::Files,
            RunError::StorageReadOnly => RunErrorKind::StorageReadOnly,
            RunError::Storage(_) => RunErrorKind::Storage,
            RunError::Internal(_) => RunErrorKind::Internal,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
