use serde::Serialize;

use crate::domain::model::provider::Provider;

/// Whether a provider can run sessions, for the UI:
/// `{ state: "available", binaryPath, version }`, `{ state: "notInstalled" }` (not on `PATH`) or
/// `{ state: "unresponsive", binaryPath }` (on `PATH`, but `--version` failed or timed out).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ProviderStatusView {
    Available {
        binary_path: String,
        version: String,
    },
    NotInstalled,
    Unresponsive {
        binary_path: String,
    },
}

impl From<&Provider> for ProviderStatusView {
    fn from(provider: &Provider) -> Self {
        let binary_path = provider
            .binary_path()
            .map(|path| path.display().to_string());
        match (binary_path, provider.version()) {
            (Some(binary_path), Some(version)) => Self::Available {
                binary_path,
                version: version.to_owned(),
            },
            (Some(binary_path), None) => Self::Unresponsive { binary_path },
            (None, _) => Self::NotInstalled,
        }
    }
}
