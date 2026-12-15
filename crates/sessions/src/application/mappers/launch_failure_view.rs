use providers::ProviderKindView;
use serde::Serialize;

use crate::domain::types::launch_failure::LaunchFailure;

/// Why a session's CLI could not start, for the UI to word in its language:
/// `{ kind: "cwdMissing", path }`, `{ kind: "providerNotInstalled", provider }` or
/// `{ kind: "spawnFailed", reason }` (`reason` is technical detail, in English).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum LaunchFailureView {
    CwdMissing { path: String },
    ProviderNotInstalled { provider: ProviderKindView },
    SpawnFailed { reason: String },
}

impl From<&LaunchFailure> for LaunchFailureView {
    fn from(failure: &LaunchFailure) -> Self {
        match failure {
            LaunchFailure::CwdMissing { path } => Self::CwdMissing {
                path: path.display().to_string(),
            },
            LaunchFailure::ProviderNotInstalled { provider } => Self::ProviderNotInstalled {
                provider: (*provider).into(),
            },
            LaunchFailure::SpawnFailed { reason } => Self::SpawnFailed {
                reason: reason.clone(),
            },
        }
    }
}
