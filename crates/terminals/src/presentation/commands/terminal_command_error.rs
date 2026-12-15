use serde::Serialize;

use crate::domain::types::terminal_error::TerminalError;

shared::command_error!(
    /// What a terminal command rejects with, for the UI: `{ kind, message }`.
    TerminalCommandError,
    TerminalErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum TerminalErrorKind {
    /// The request itself is wrong (size, path, id format).
    InvalidInput,
    NotFound,
    NotRunning,
    /// The PTY could not do it (spawn, resize, I/O).
    Pty,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: input or a resize racing the exit of its process.
impl shared::CommandFailureKind for TerminalErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::NotRunning)
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`). The message is the
/// error's whole cause chain (`shared::error_chain`).
impl From<TerminalError> for TerminalCommandError {
    fn from(error: TerminalError) -> Self {
        let kind = match &error {
            TerminalError::InvalidSize { .. }
            | TerminalError::RelativeWorkingDirectory(_)
            | TerminalError::InvalidId(_) => TerminalErrorKind::InvalidInput,
            TerminalError::NotFound(_) => TerminalErrorKind::NotFound,
            TerminalError::NotRunning(_) => TerminalErrorKind::NotRunning,
            TerminalError::Pty(_) => TerminalErrorKind::Pty,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
