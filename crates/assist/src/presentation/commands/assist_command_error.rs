use serde::Serialize;

use crate::domain::types::assist_error::AssistError;
use crate::domain::types::assist_failure_kind::AssistFailureKind;

shared::command_error!(
    /// What an assist command rejects with, for the UI: `{ kind, message }`. Once a request runs,
    /// its failures arrive as `assist-progress` errors instead.
    AssistCommandError,
    AssistErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AssistErrorKind {
    /// The request breaks a rule (blank instruction, a model that is not one word, too many
    /// mentions, a relative root…); the message names the field.
    InvalidInput,
    /// The root is no open project's folder nor a session's.
    UnknownRoot,
    /// The file or a mention resolves outside the root.
    OutsideRoot,
    /// The root, the file or a mention does not exist.
    NotFound,
    /// A mentioned file cannot be given as context (binary, too large).
    UnusableMention,
    /// The CLI is not installed (not on the login-shell `PATH`).
    CliMissing,
    /// The CLI could not be started.
    Failed,
    /// The command could not run (an internal error).
    Internal,
}

impl shared::CommandFailureKind for AssistErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::InvalidInput | Self::NotFound | Self::UnusableMention | Self::CliMissing
        )
    }
}

/// A pure mapping, the message with the error's causes: the command reports the failure
/// (`ReportCommandFailure`).
impl From<AssistError> for AssistCommandError {
    fn from(error: AssistError) -> Self {
        let kind = match &error {
            AssistError::InvalidInput { .. } => AssistErrorKind::InvalidInput,
            AssistError::UnknownRoot(_) => AssistErrorKind::UnknownRoot,
            AssistError::OutsideRoot(_) => AssistErrorKind::OutsideRoot,
            AssistError::NotFound(_) => AssistErrorKind::NotFound,
            AssistError::UnusableMention { .. } | AssistError::Unreadable { .. } => {
                AssistErrorKind::UnusableMention
            }
            AssistError::NotStarted { failure, .. }
                if failure.kind == AssistFailureKind::CliMissing =>
            {
                AssistErrorKind::CliMissing
            }
            AssistError::NotStarted { .. } => AssistErrorKind::Failed,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
