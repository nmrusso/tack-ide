use providers::ProviderKindView;
use serde::Deserialize;

/// The launch options a new session of `provider` in a project starts from: the last ones used
/// there, else the provider's defaults.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DefaultLaunchOptionsQuery {
    pub project_id: String,
    pub provider: ProviderKindView,
}
