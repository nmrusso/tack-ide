use std::path::PathBuf;

use crate::domain::types::catalog_item_kind::CatalogItemKind;
use crate::domain::types::catalog_source::CatalogSource;

/// The definition that wins over a shadowed one (same name, same namespace).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shadowing {
    pub source: CatalogSource,
    pub kind: CatalogItemKind,
    pub path: PathBuf,
}
