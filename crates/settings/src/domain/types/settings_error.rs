use thiserror::Error;

/// Everything that can go wrong in the Settings module.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SettingsError {
    #[error(
        "the setting `{key}` was saved by a newer app (shape {stored}; this app knows up to {known})"
    )]
    NewerSchema {
        key: String,
        stored: u32,
        known: u32,
    },
    #[error("the setting `{key}` has an invalid shape version {version}")]
    InvalidSchemaVersion { key: String, version: u32 },
    #[error("the setting `{key}` cannot be upgraded from shape {from}: {reason}")]
    UpgradeFailed {
        key: String,
        from: u32,
        reason: String,
    },
    #[error("the setting `{key}` has an invalid value: {reason}")]
    InvalidValue { key: String, reason: String },
    /// The database only accepts reads (written by a newer app, or it failed to open): nothing
    /// can be saved on this run.
    #[error("the change cannot be saved: the database is read-only")]
    StorageReadOnly,
    #[error("the settings cannot be read or saved: {0}")]
    Storage(String),
    /// A change the user asked for breaks a rule (`field` is its path, e.g. `terminal.fontSize`).
    #[error("`{field}` is invalid: {reason}")]
    InvalidInput { field: String, reason: String },
}

impl SettingsError {
    /// The stored value cannot be used (the setting falls back to its default); the storage
    /// itself works.
    pub fn is_unusable_value(&self) -> bool {
        matches!(
            self,
            Self::NewerSchema { .. }
                | Self::InvalidSchemaVersion { .. }
                | Self::UpgradeFailed { .. }
                | Self::InvalidValue { .. }
        )
    }

    /// A rejected input: `field` breaks a rule.
    pub fn invalid_input(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        }
    }
}
