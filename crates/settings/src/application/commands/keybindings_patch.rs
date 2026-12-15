use std::collections::BTreeMap;

use serde::Deserialize;

/// Changes to the shortcut overrides, applied in order: `replaceAll` drops every override first
/// (importing a JSON file), `reset` puts actions back on their default binding, `set` binds
/// actions (`null`: unbound).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct KeybindingsPatch {
    #[serde(default)]
    #[specta(optional)]
    pub replace_all: bool,
    #[serde(default)]
    #[specta(optional)]
    pub reset: Vec<String>,
    #[serde(default)]
    #[specta(optional)]
    pub set: BTreeMap<String, Option<String>>,
}
