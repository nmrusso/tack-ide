use std::path::Path;

use crate::domain::types::catalog_error::CatalogError;
use crate::domain::types::catalog_file::CatalogFile;
use crate::domain::types::catalog_scope::CatalogScope;
use crate::domain::types::watch_target::WatchTarget;

/// Port: where skills, commands, agents and prompts are defined on disk.
pub trait CatalogSources: Send + Sync {
    /// Every definition file available to a session working in `root` (`None`: only the
    /// user's, the enabled plugins' and Codex's). Tolerant: a folder that is missing or cannot
    /// be read contributes nothing.
    fn locate(&self, root: Option<&Path>) -> Vec<CatalogFile>;

    /// The text of a definition file (invalid UTF-8 replaced).
    ///
    /// # Errors
    ///
    /// `NotFound`, `TooLarge` over the adapter's limit, `Io`.
    fn read(&self, path: &Path) -> Result<String, CatalogError>;

    /// The start of a definition file that its listing needs (the frontmatter and the body's first
    /// line of text, `CatalogItem::listing_header_len`), the rest left unread (invalid UTF-8
    /// replaced). It may hold more than that, or less when the adapter's cap is reached first.
    ///
    /// # Errors
    ///
    /// `NotFound`, `Io`.
    fn read_header(&self, path: &Path) -> Result<String, CatalogError>;

    /// The folders to follow so that a change to what `locate` finds for `scope` is noticed
    /// (they may not exist yet).
    fn watch_targets(&self, scope: &CatalogScope) -> Vec<WatchTarget>;
}
