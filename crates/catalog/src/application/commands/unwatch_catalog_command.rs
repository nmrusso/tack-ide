use serde::Deserialize;

/// Stops following `root`'s own catalog folders (the user's keep being followed).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UnwatchCatalogCommand {
    pub root: String,
}
