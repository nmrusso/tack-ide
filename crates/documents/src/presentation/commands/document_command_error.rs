use serde::Serialize;

use crate::domain::types::document_error::DocumentError;

shared::command_error!(
    /// What a document command rejects with, for the UI: `{ kind, message }`.
    DocumentCommandError,
    DocumentErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum DocumentErrorKind {
    /// The request itself is wrong (an id, or a text that is no path).
    InvalidInput,
    /// The session is not open.
    SessionNotFound,
    /// A path of another machine: never touched.
    NetworkPath,
    /// Nothing is there (any more).
    NotFound,
    /// A folder, a device, or something else in the place of the recorded file.
    NotAFile,
    /// The session does not have it.
    NotRecorded,
    /// A program, a script or a shortcut: not opened with the system.
    Executable,
    /// The file could not be read.
    Unreadable,
    /// The system could not be asked to open it.
    OpenFailed,
    /// The file manager could not be asked to show it.
    RevealFailed,
    /// The database only accepts reads: nothing can be saved on this run.
    StorageReadOnly,
    /// The change could not be saved.
    Storage,
    /// The command's background task broke.
    Internal,
}

/// Expected answers, not failures: a file that is gone or was never one, a program that is not
/// opened.
impl shared::CommandFailureKind for DocumentErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::NetworkPath | Self::NotFound | Self::NotAFile | Self::Executable
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<DocumentError> for DocumentCommandError {
    fn from(error: DocumentError) -> Self {
        let kind = match &error {
            DocumentError::InvalidId(_) | DocumentError::InvalidPath(_) => {
                DocumentErrorKind::InvalidInput
            }
            DocumentError::SessionNotFound(_) => DocumentErrorKind::SessionNotFound,
            DocumentError::NetworkPath(_) => DocumentErrorKind::NetworkPath,
            DocumentError::NotFound(_) => DocumentErrorKind::NotFound,
            DocumentError::NotAFile(_) => DocumentErrorKind::NotAFile,
            DocumentError::NotRecorded(_) => DocumentErrorKind::NotRecorded,
            DocumentError::Executable(_) => DocumentErrorKind::Executable,
            DocumentError::Unreadable { .. } => DocumentErrorKind::Unreadable,
            DocumentError::OpenFailed { .. } => DocumentErrorKind::OpenFailed,
            DocumentError::RevealFailed { .. } => DocumentErrorKind::RevealFailed,
            DocumentError::StorageReadOnly => DocumentErrorKind::StorageReadOnly,
            DocumentError::Storage(_) => DocumentErrorKind::Storage,
            // No command follows a folder.
            DocumentError::WatchFailed { .. } => DocumentErrorKind::Internal,
        };
        Self::new(kind, error.to_string())
    }
}
