use serde::Serialize;

use crate::domain::types::files_error::FilesError;

shared::command_error!(
    /// What a files command rejects with, for the UI: `{ kind, message }`.
    FilesCommandError,
    FilesErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FilesErrorKind {
    /// The request itself is wrong (relative root, invalid name).
    InvalidInput,
    /// Nothing is there.
    NotFound,
    /// The root is no open project's folder nor a live session's.
    UnknownRoot,
    /// The path resolves outside the root (`..`, an absolute path or a symlink).
    OutsideRoot,
    /// The new name or place is taken; nothing was replaced.
    AlreadyExists,
    /// A folder was expected.
    NotADirectory,
    /// A file was expected.
    NotAFile,
    /// The root itself cannot be renamed, moved or deleted.
    RootNotModifiable,
    /// A folder cannot be moved inside itself.
    MoveIntoItself,
    /// The file changed on disk since it was read: offer View diff / Reload / Overwrite.
    FileChangedSinceRead,
    /// The filesystem refused (permissions, disk full…).
    Io,
    /// The system trash refused; nothing was deleted.
    TrashFailed,
    /// The root cannot be watched.
    WatchFailed,
    /// The file manager could not be opened.
    RevealFailed,
    /// The command could not run (an internal error).
    Internal,
}

/// Expected answers, not failures: an entry an agent just removed, a name taken, a save that would overwrite an agent's change (the UI offers the diff).
impl shared::CommandFailureKind for FilesErrorKind {
    fn is_expected(&self) -> bool {
        matches!(
            self,
            Self::NotFound | Self::AlreadyExists | Self::FileChangedSinceRead
        )
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<FilesError> for FilesCommandError {
    fn from(error: FilesError) -> Self {
        let kind = match &error {
            FilesError::RelativeRoot(_) | FilesError::InvalidName { .. } => {
                FilesErrorKind::InvalidInput
            }
            FilesError::NotFound(_) => FilesErrorKind::NotFound,
            FilesError::UnknownRoot(_) => FilesErrorKind::UnknownRoot,
            FilesError::OutsideRoot(_) => FilesErrorKind::OutsideRoot,
            FilesError::AlreadyExists(_) => FilesErrorKind::AlreadyExists,
            FilesError::NotADirectory(_) => FilesErrorKind::NotADirectory,
            FilesError::NotAFile(_) => FilesErrorKind::NotAFile,
            FilesError::RootNotModifiable(_) => FilesErrorKind::RootNotModifiable,
            FilesError::MoveIntoItself { .. } => FilesErrorKind::MoveIntoItself,
            FilesError::FileChangedSinceRead(_) => FilesErrorKind::FileChangedSinceRead,
            // No files command reads under a cap (only other modules do, through the port).
            FilesError::Io { .. } | FilesError::TooLarge { .. } => FilesErrorKind::Io,
            FilesError::Trash { .. } => FilesErrorKind::TrashFailed,
            FilesError::Watch { .. } => FilesErrorKind::WatchFailed,
            FilesError::Reveal { .. } => FilesErrorKind::RevealFailed,
        };
        Self::new(kind, error.to_string())
    }
}
