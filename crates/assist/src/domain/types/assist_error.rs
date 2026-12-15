use std::error::Error as StdError;

use thiserror::Error;

use crate::domain::types::assist_failure::AssistFailure;

/// A request the Assist module refuses before anything runs (what goes wrong once the CLI runs
/// arrives as an `AssistFailure` in the progress).
///
/// A refusal caused by an adapter (the filesystem, spawning the CLI) keeps that adapter's error
/// as its `source()`; its message describes only itself (the command reports the whole chain).
#[derive(Debug, Error)]
pub enum AssistError {
    /// A field of the request breaks a rule (`field` is its name, e.g. `instruction`).
    #[error("`{field}` is invalid: {reason}")]
    InvalidInput { field: String, reason: String },
    /// The root is no open project's folder nor a session's.
    #[error("`{0}` is not an open project's folder nor a session's")]
    UnknownRoot(String),
    /// A path (the file, a mention) is not inside the root.
    #[error("`{0}` is outside the project folder")]
    OutsideRoot(String),
    /// A path (the root, the file, a mention) does not exist or is not what it should be.
    #[error("`{0}` was not found")]
    NotFound(String),
    /// A mentioned file cannot be given as context (binary, too large).
    #[error("`{path}` cannot be used as context: {reason}")]
    UnusableMention { path: String, reason: String },
    /// A path (the root, the file, a mention) cannot be read: the filesystem failed.
    #[error("`{path}` cannot be used as context")]
    Unreadable {
        path: String,
        #[source]
        source: Box<dyn StdError + Send + Sync>,
    },
    /// The CLI could not be started (missing, or it failed to spawn: `cause`).
    #[error("{}", failure.message)]
    NotStarted {
        failure: AssistFailure,
        #[source]
        cause: Option<Box<dyn StdError + Send + Sync>>,
    },
}

impl AssistError {
    pub fn invalid_input(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        }
    }

    /// The CLI could not be started, as `failure` tells the user; `cause` is why, when spawning
    /// it failed.
    pub fn not_started(
        failure: AssistFailure,
        cause: Option<Box<dyn StdError + Send + Sync>>,
    ) -> Self {
        Self::NotStarted { failure, cause }
    }
}
