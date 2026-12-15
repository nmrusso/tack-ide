use serde::Serialize;

use crate::application::mappers::catalog_item_kind_view::CatalogItemKindView;
use crate::application::mappers::catalog_source_view::CatalogSourceView;
use crate::domain::types::shadowing::Shadowing;

/// The definition that wins over this one (same name): Claude Code uses that one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ShadowingView {
    pub source: CatalogSourceView,
    pub kind: CatalogItemKindView,
    /// The winner's `path` (an item of the same listing).
    pub path: String,
}

impl From<&Shadowing> for ShadowingView {
    fn from(shadowing: &Shadowing) -> Self {
        Self {
            source: (&shadowing.source).into(),
            kind: shadowing.kind.into(),
            path: shadowing.path.display().to_string(),
        }
    }
}
