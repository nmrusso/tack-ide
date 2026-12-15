use serde::Serialize;

use crate::domain::types::settings_error::SettingsError;

shared::command_error!(
    /// What a settings command rejects with, for the UI: `{ kind, message }`.
    SettingsCommandError,
    SettingsErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SettingsErrorKind {
    /// The command's background task failed (a bug, not the request).
    Internal,
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    StorageReadOnly,
    /// The settings could not be read or saved.
    Storage,
    /// A stored value cannot be used.
    InvalidValue,
    /// A change breaks a rule (the message names the field).
    InvalidInput,
}

impl shared::CommandFailureKind for SettingsErrorKind {
    fn is_expected(&self) -> bool {
        false
    }
}

/// A pure mapping: the command reports the failure (`ReportCommandFailure`).
impl From<SettingsError> for SettingsCommandError {
    fn from(error: SettingsError) -> Self {
        let kind = match &error {
            SettingsError::StorageReadOnly => SettingsErrorKind::StorageReadOnly,
            SettingsError::Storage(_) => SettingsErrorKind::Storage,
            SettingsError::NewerSchema { .. }
            | SettingsError::InvalidSchemaVersion { .. }
            | SettingsError::UpgradeFailed { .. }
            | SettingsError::InvalidValue { .. } => SettingsErrorKind::InvalidValue,
            SettingsError::InvalidInput { .. } => SettingsErrorKind::InvalidInput,
        };
        Self::new(kind, error.to_string())
    }
}
