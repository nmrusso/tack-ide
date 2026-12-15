use providers::ProviderKindView;
use serde::Deserialize;

/// The name a new session of `provider` would get in the project if it were created now without
/// one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestSessionNameQuery {
    pub project_id: String,
    pub provider: ProviderKindView,
}
