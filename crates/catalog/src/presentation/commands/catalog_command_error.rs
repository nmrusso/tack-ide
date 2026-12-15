use serde::Serialize;

use crate::domain::types::catalog_error::CatalogError;

shared::command_error!(
    /// What a catalog command rejects with, for the UI: `{ kind, message }`.
    CatalogCommandError,
    CatalogErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CatalogErrorKind {
    /// The request itself is wrong (a relative path).
    InvalidInput,
    /// The root is no open project's folder nor a live session's.
    UnknownRoot,
    /// The path is not an item a listing returned (list again).
    NotListed,
    /// The file is gone (list again).
    NotFound,
    /// The file is too large to show.
    TooLarge,
    /// Reading failed.
    Io,
    /// The folders cannot be followed.
    Watch,
    /// The command could not run (an internal error).
    Internal,
}

/// Expected answers, not failures: an item deleted since it was listed, a file too large.
impl shared::CommandFailureKind for CatalogErrorKind {
    fn is_expected(&self) -> bool {
        matches!(self, Self::NotFound | Self::NotListed | Self::TooLarge)
    }
}

/// A pure mapping, the message with the error's causes: the command reports the failure
/// (`ReportCommandFailure`).
impl From<CatalogError> for CatalogCommandError {
    fn from(error: CatalogError) -> Self {
        let kind = match &error {
            CatalogError::InvalidInput(_) => CatalogErrorKind::InvalidInput,
            CatalogError::UnknownRoot(_) => CatalogErrorKind::UnknownRoot,
            CatalogError::NotListed(_) => CatalogErrorKind::NotListed,
            CatalogError::NotFound(_) => CatalogErrorKind::NotFound,
            CatalogError::TooLarge { .. } => CatalogErrorKind::TooLarge,
            CatalogError::Io { .. } => CatalogErrorKind::Io,
            CatalogError::Watch { .. } => CatalogErrorKind::Watch,
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
