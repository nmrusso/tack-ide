use serde::Deserialize;

/// Follows the catalog's folders: the user's (always) and `root`'s own. Changes arrive as
/// `CatalogChanged`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct WatchCatalogCommand {
    pub root: Option<String>,
}
