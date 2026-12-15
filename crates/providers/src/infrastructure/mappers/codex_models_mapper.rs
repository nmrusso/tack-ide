//! Codex's `models_cache.json` → the models it offers (checked on the file `codex-cli 0.169`
//! keeps): `{"models": [{"slug", "display_name", "visibility", "priority", …}, …], …}`. `slug` is
//! what `codex -m` takes; its own picker shows the ones whose `visibility` is `list`, by
//! `priority`. The file is Codex's, not a contract: whatever does not look like that is skipped.

use serde::Deserialize;
use serde_json::Value;

use crate::domain::model::provider_model::ProviderModel;

#[derive(Deserialize)]
struct ModelsCache {
    models: Vec<Value>,
}

/// The models listed in `content`, in Codex's order; none when it is not a models cache.
pub(crate) fn listed_models(content: &[u8]) -> Vec<ProviderModel> {
    let Ok(cache) = serde_json::from_slice::<ModelsCache>(content) else {
        return Vec::new();
    };
    let mut listed: Vec<(i64, ProviderModel)> = cache.models.iter().filter_map(listed).collect();
    listed.sort_by_key(|(priority, _)| *priority);
    listed.into_iter().map(|(_, model)| model).collect()
}

/// One entry with its priority (last without one); `None` when Codex hides it or it is no model.
fn listed(entry: &Value) -> Option<(i64, ProviderModel)> {
    let text = |field: &str| entry.get(field).and_then(Value::as_str);
    if text("visibility") != Some("list") {
        return None;
    }
    let model = ProviderModel::new(text("slug")?, text("display_name"))?;
    let priority = entry
        .get("priority")
        .and_then(Value::as_i64)
        .unwrap_or(i64::MAX);
    Some((priority, model))
}
