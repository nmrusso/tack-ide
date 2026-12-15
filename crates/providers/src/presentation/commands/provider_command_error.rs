use serde::Serialize;

shared::command_error!(
    /// What a provider command rejects with, for the UI: `{ kind, message }`.
    ProviderCommandError,
    ProviderErrorKind
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ProviderErrorKind {
    /// The detection itself broke (its background task failed).
    Internal,
}

/// Every provider command error is a failure.
impl shared::CommandFailureKind for ProviderErrorKind {
    fn is_expected(&self) -> bool {
        false
    }
}
