use serde::Serialize;

use crate::domain::types::resource_error::ResourceError;

shared::command_error!(
    /// What a resources command rejects with, for the UI: `{ kind, message }`.
    ResourcesCommandError,
    ResourcesErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ResourcesErrorKind {
    /// The request itself is wrong (an interval out of range).
    InvalidInput,
    /// The system does not say (no `/proc`).
    Unavailable,
    /// The command could not run (an internal error).
    Internal,
}

impl shared::CommandFailureKind for ResourcesErrorKind {
    fn is_expected(&self) -> bool {
        false
    }
}

/// A pure mapping, the message with the error's causes: the command reports the failure
/// (`ReportCommandFailure`).
impl From<ResourceError> for ResourcesCommandError {
    fn from(error: ResourceError) -> Self {
        let kind = match &error {
            ResourceError::InvalidInput { .. } => ResourcesErrorKind::InvalidInput,
            ResourceError::Unavailable(_) | ResourceError::Unreadable { .. } => {
                ResourcesErrorKind::Unavailable
            }
        };
        Self::new(kind, shared::error_chain(&error))
    }
}
