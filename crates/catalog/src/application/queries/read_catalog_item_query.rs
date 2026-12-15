use serde::Deserialize;

/// The file of a listed item, to render.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReadCatalogItemQuery {
    /// An item's `path`, as a listing returned it (nothing else can be read).
    pub path: String,
}
