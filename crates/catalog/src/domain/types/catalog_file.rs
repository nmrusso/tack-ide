use std::path::PathBuf;

use crate::domain::types::catalog_item_kind::CatalogItemKind;
use crate::domain::types::catalog_source::CatalogSource;

/// A definition file found on disk, before it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogFile {
    pub kind: CatalogItemKind,
    pub source: CatalogSource,
    /// Absolute; the file itself (`SKILL.md` for a skill).
    pub path: PathBuf,
    /// The name its location gives it (a skill's folder, a command's file stem); the
    /// frontmatter's `name` may override it.
    pub default_name: String,
}
