use serde::Serialize;

use crate::application::mappers::cli_compatibility_view::CliCompatibilityView;
use crate::application::mappers::provider_kind_view::ProviderKindView;
use crate::application::mappers::provider_status_view::ProviderStatusView;
use crate::domain::model::provider::Provider;

/// A provider as the UI sees it. Only `status.state === "available"` can start sessions;
/// `cliCompatibility` says whether its version is one the app was tested with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderView {
    pub kind: ProviderKindView,
    pub status: ProviderStatusView,
    pub cli_compatibility: CliCompatibilityView,
}

impl From<&Provider> for ProviderView {
    fn from(provider: &Provider) -> Self {
        Self {
            kind: provider.kind().into(),
            status: provider.into(),
            cli_compatibility: provider.into(),
        }
    }
}
