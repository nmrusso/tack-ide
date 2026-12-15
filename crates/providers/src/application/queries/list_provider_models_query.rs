use serde::Deserialize;

use crate::application::mappers::provider_kind_view::ProviderKindView;

/// The models a session (or the code assistant) of `provider` can be started with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListProviderModelsQuery {
    pub provider: ProviderKindView,
}
