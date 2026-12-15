use serde::Serialize;

use crate::domain::model::provider_model::ProviderModel;

/// A model to choose: `id` is what the CLI gets (and what is saved), `name` what is shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModelView {
    pub id: String,
    pub name: String,
}

impl From<&ProviderModel> for ProviderModelView {
    fn from(model: &ProviderModel) -> Self {
        Self {
            id: model.id().to_owned(),
            name: model.name().to_owned(),
        }
    }
}
