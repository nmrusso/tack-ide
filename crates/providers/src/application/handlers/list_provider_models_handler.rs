use std::collections::HashSet;
use std::sync::Arc;

use crate::application::mappers::provider_model_view::ProviderModelView;
use crate::application::queries::list_provider_models_query::ListProviderModelsQuery;
use crate::domain::model::provider_model::ProviderModel;
use crate::domain::services::model_catalog::ModelCatalog;
use crate::domain::types::provider_kind::ProviderKind;

/// The models to offer for a provider: the aliases its documentation names (Claude), then the
/// ones its CLI recorded (Codex), each once and at most `MAX_MODELS`. A suggestion, not a limit:
/// any other model name can still be typed, so an empty list is a valid answer.
///
/// Blocking (reads a file): async entry points run it on a blocking thread.
#[derive(Clone)]
pub struct ListProviderModelsHandler {
    catalog: Arc<dyn ModelCatalog>,
}

impl ListProviderModelsHandler {
    /// Most models offered.
    pub const MAX_MODELS: usize = 50;

    pub(crate) fn new(catalog: Arc<dyn ModelCatalog>) -> Self {
        Self { catalog }
    }

    pub fn handle(&self, query: ListProviderModelsQuery) -> Vec<ProviderModelView> {
        let kind = ProviderKind::from(query.provider);
        let documented = match kind {
            ProviderKind::Claude => ProviderModel::claude_aliases(),
            ProviderKind::Codex => Vec::new(),
        };
        let mut listed = HashSet::new();
        documented
            .into_iter()
            .chain(self.catalog.recorded_models(kind))
            .filter(|model| listed.insert(model.id().to_owned()))
            .take(Self::MAX_MODELS)
            .map(|model| ProviderModelView::from(&model))
            .collect()
    }
}
