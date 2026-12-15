use crate::domain::types::catalog_scope::CatalogScope;

/// Port: told when the folders a `CatalogWatcher` follows for a scope change.
pub trait CatalogChangeListener: Send + Sync {
    fn changed(&self, scope: &CatalogScope);
}
