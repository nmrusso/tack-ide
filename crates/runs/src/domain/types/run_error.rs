use sessions::SessionId;
use shared::{FailureCause, SharedError};
use thiserror::Error;

use crate::domain::model::preview::PreviewId;
use crate::domain::model::run::RunId;
use crate::domain::model::run_configuration_key::RunConfigurationKey;

/// Everything that can go wrong in the Runs module (inputs, rules and its ports). A failure of a
/// port keeps its cause as its `source`; its message describes only itself (the command boundary
/// renders the whole chain).
#[derive(Debug, Error)]
pub enum RunError {
    #[error("invalid id `{0}`")]
    InvalidId(String),
    /// A field of a run configuration breaks its rule (the reason says which).
    #[error("invalid run configuration: {0}")]
    InvalidConfiguration(String),
    /// A worktree that is not an absolute folder path.
    #[error("invalid worktree `{0}`: it must be an absolute folder path")]
    InvalidWorktree(String),
    #[error("run configuration `{0}` not found")]
    ConfigurationNotFound(RunConfigurationKey),
    /// A detected configuration cannot be deleted (only a saved change of it).
    #[error("run configuration `{0}` is detected from the project's files: it cannot be deleted")]
    DetectedConfiguration(RunConfigurationKey),
    #[error("run {0} not found")]
    RunNotFound(RunId),
    /// The configuration already runs in that worktree (one run per configuration and worktree).
    #[error("`{name}` already runs in {worktree}")]
    AlreadyRunning { name: String, worktree: String },
    /// Stop and similar need a live run.
    #[error("run {0} is not running")]
    NotRunning(RunId),
    /// A restart of the run is in flight: it refuses start, restart and stop until it ends.
    #[error("`{0}` is restarting")]
    Restarting(String),
    /// A live run is stopped before it is forgotten.
    #[error("run {0} is still running")]
    StillRunning(RunId),
    /// No free port to give the run.
    #[error("no free port for `{0}`")]
    NoFreePort(String),
    /// The run's terminal could not be started or stopped.
    #[error("terminal failure")]
    Terminal(#[source] FailureCause),
    /// A preview only shows loopback pages (and never the app's own).
    #[error("the preview cannot show `{url}`: {reason}")]
    UrlRefused { url: String, reason: String },
    #[error("preview {0} not found")]
    PreviewNotFound(PreviewId),
    /// The preview's webview failed (open, navigate, capture…).
    #[error("preview failure")]
    Preview(#[source] FailureCause),
    /// A pick sent by a previewed page that is not one (untrusted input).
    #[error("invalid pick: {0}")]
    InvalidPick(String),
    /// A snapshot path that is not one the app saved.
    #[error("`{0}` is not a preview snapshot")]
    NotASnapshot(String),
    #[error("there is nothing to send")]
    NothingToSend,
    /// An annotation's note is too long.
    #[error("a note has at most {max} characters")]
    NoteTooLong { max: usize },
    #[error("session {0} not found")]
    SessionNotFound(SessionId),
    /// The session cannot take the message now (the reason says why).
    #[error("the session cannot take the message")]
    SessionUnavailable(#[source] FailureCause),
    #[error("the message could not be sent")]
    SendFailed(#[source] FailureCause),
    /// A file (snapshot, profile folder) could not be written or read.
    #[error("file failure")]
    Files(#[source] FailureCause),
    /// The database only accepts reads: nothing can be saved on this run.
    #[error("the change cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the change cannot be saved")]
    Storage(#[source] FailureCause),
    /// A background task broke.
    #[error("internal failure")]
    Internal(#[from] SharedError),
}
