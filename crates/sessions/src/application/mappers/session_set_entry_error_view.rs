use serde::Serialize;

use crate::domain::types::session_error::SessionError;

/// Why an entry of a set could not come back, for the UI: `"storageReadOnly"` (the database only
/// accepts reads on this run) or `"storage"` (it could not be saved).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum SessionSetEntryErrorView {
    StorageReadOnly,
    Storage,
}

impl From<&SessionError> for SessionSetEntryErrorView {
    fn from(error: &SessionError) -> Self {
        match error {
            SessionError::StorageReadOnly => Self::StorageReadOnly,
            _ => Self::Storage,
        }
    }
}
