use std::path::PathBuf;

use crate::domain::types::document_kind::DocumentKind;
use crate::domain::types::document_origin::DocumentOrigin;

/// A file found on disk, to record in a session: `path` is resolved (canonical).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundDocument {
    pub path: PathBuf,
    pub kind: DocumentKind,
    pub origin: DocumentOrigin,
}
