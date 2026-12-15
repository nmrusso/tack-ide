use std::sync::Arc;

use providers::wiring::{ProviderHandlers, ProviderPorts};
use providers::{
    ListProviderModelsQuery, ModelCatalog, ProviderKind, ProviderKindView, ProviderModel,
};
use serde_json::json;

use crate::fakes::FakeLocator;

/// The CLI of `kind` recorded `ids`.
struct Recorded {
    kind: ProviderKind,
    ids: Vec<String>,
}

impl ModelCatalog for Recorded {
    fn recorded_models(&self, kind: ProviderKind) -> Vec<ProviderModel> {
        self.ids
            .iter()
            .filter(|_| kind == self.kind)
            .filter_map(|id| ProviderModel::new(id, Some(&format!("The {id}"))))
            .collect()
    }
}

fn recorded(kind: ProviderKind, ids: &[&str]) -> Recorded {
    Recorded {
        kind,
        ids: ids.iter().map(|id| (*id).to_owned()).collect(),
    }
}

/// The ids offered for `provider`, with `catalog` as what the CLIs recorded.
fn ids(catalog: Recorded, provider: ProviderKindView) -> Vec<String> {
    let handlers = ProviderHandlers::build(ProviderPorts {
        models: Arc::new(catalog),
        ..ProviderPorts::with_defaults(Arc::new(FakeLocator::default()))
    });
    handlers
        .list_provider_models
        .handle(ListProviderModelsQuery { provider })
        .into_iter()
        .map(|model| model.id)
        .collect()
}

#[test]
fn claude_offers_its_documented_aliases_then_what_its_cli_recorded_each_once() {
    let catalog = recorded(ProviderKind::Claude, &["sonnet", "extra-model"]);

    assert_eq!(
        ids(catalog, ProviderKindView::Claude),
        [
            "opus",
            "sonnet",
            "haiku",
            "fable",
            "opusplan",
            "extra-model"
        ]
    );
}

#[test]
fn codex_offers_only_what_its_cli_recorded_in_its_order() {
    let catalog = recorded(ProviderKind::Codex, &["model-b", "model-a", "model-b"]);

    assert_eq!(
        ids(catalog, ProviderKindView::Codex),
        ["model-b", "model-a"]
    );
    assert!(ids(recorded(ProviderKind::Codex, &[]), ProviderKindView::Codex).is_empty());
}

#[test]
fn an_endless_list_is_cut() {
    let many: Vec<String> = (0..500).map(|number| format!("model-{number}")).collect();
    let catalog = Recorded {
        kind: ProviderKind::Codex,
        ids: many,
    };

    assert_eq!(ids(catalog, ProviderKindView::Codex).len(), 50);
}

#[test]
fn a_model_reaches_the_ui_with_its_id_and_its_name() {
    let handlers = ProviderHandlers::build(ProviderPorts {
        models: Arc::new(recorded(ProviderKind::Codex, &["model-a"])),
        ..ProviderPorts::with_defaults(Arc::new(FakeLocator::default()))
    });
    let query = serde_json::from_value(json!({ "provider": "codex" })).expect("query");

    let models = handlers.list_provider_models.handle(query);

    assert_eq!(
        serde_json::to_value(models).expect("json"),
        json!([{ "id": "model-a", "name": "The model-a" }])
    );
}
