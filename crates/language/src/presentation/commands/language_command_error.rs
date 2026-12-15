use serde::Serialize;

use crate::domain::types::language_error::LanguageError;

shared::command_error!(
    /// What a language command rejects with, for the UI: `{ kind, message }`.
    LanguageCommandError,
    LanguageErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LanguageErrorKind {
    /// The request itself is wrong (relative root or document, language id, id format).
    InvalidInput,
    /// The root is no open project's folder nor a live session's: no server starts there.
    UnknownRoot,
    /// No live server with that id.
    NotFound,
    /// The server is gone (stopped or exited): open a document to start it again.
    NotRunning,
    /// The server process could not be started or reached.
    Process,
    /// The command could not run (an internal error).
    Internal,
}

/// Expected answers, not failures: a server that stopped (opening a document starts it again).
impl shared::CommandFailureKind for LanguageErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::NotRunning)
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<LanguageError> for LanguageCommandError {
    fn from(error: LanguageError) -> Self {
        let kind = match &error {
            LanguageError::InvalidLanguage(_)
            | LanguageError::RelativeRoot(_)
            | LanguageError::RelativeDocument(_)
            | LanguageError::InvalidId(_) => LanguageErrorKind::InvalidInput,
            LanguageError::UnknownRoot(_) => LanguageErrorKind::UnknownRoot,
            LanguageError::NotFound(_) => LanguageErrorKind::NotFound,
            LanguageError::NotRunning(_) | LanguageError::ShuttingDown => {
                LanguageErrorKind::NotRunning
            }
            LanguageError::Process(_) => LanguageErrorKind::Process,
        };
        Self::new(kind, error.to_string())
    }
}
