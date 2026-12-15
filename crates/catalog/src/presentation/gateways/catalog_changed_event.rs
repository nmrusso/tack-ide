use serde::{Deserialize, Serialize};

use crate::domain::events::catalog_changed::CatalogChanged;

/// `CatalogChanged` as a typed Tauri event for the UI: refetch the catalog of `root` (every
/// catalog when `root` is `null`: the user's, a plugin's or Codex's definitions changed).
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
pub struct CatalogChangedEvent {
    /// The working tree, as given to `watch_catalog`; `null` for the user's folders.
    pub root: Option<String>,
}

impl From<CatalogChanged> for CatalogChangedEvent {
    fn from(event: CatalogChanged) -> Self {
        Self {
            root: event.root.map(|root| root.display().to_string()),
        }
    }
}
