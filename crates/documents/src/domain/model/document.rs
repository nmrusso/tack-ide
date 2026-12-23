use std::path::{Path, PathBuf};

use shared::Timestamp;

use crate::domain::types::document_kind::DocumentKind;
use crate::domain::types::document_origin::DocumentOrigin;
use crate::domain::types::found_document::FoundDocument;

/// A file a session wrote, named or printed. `path` was resolved when it was recorded (no link in
/// it): what gives access to it is that very path, whatever takes its place later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    path: PathBuf,
    kind: DocumentKind,
    origin: DocumentOrigin,
    first_at: Timestamp,
    last_at: Timestamp,
}

impl Document {
    pub fn new(found: FoundDocument, at: Timestamp) -> Self {
        Self {
            path: found.path,
            kind: found.kind,
            origin: found.origin,
            first_at: at,
            last_at: at,
        }
    }

    /// As it was saved.
    pub fn restored(found: FoundDocument, first_at: Timestamp, last_at: Timestamp) -> Self {
        Self {
            last_at,
            ..Self::new(found, first_at)
        }
    }

    /// Written or named once more: the strongest reason it is there for stays.
    pub(crate) fn seen_again(&mut self, origin: DocumentOrigin, at: Timestamp) {
        self.origin = self.origin.max(origin);
        self.last_at = self.last_at.max(at);
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn kind(&self) -> DocumentKind {
        self.kind
    }

    pub fn origin(&self) -> DocumentOrigin {
        self.origin
    }

    pub fn first_at(&self) -> Timestamp {
        self.first_at
    }

    pub fn last_at(&self) -> Timestamp {
        self.last_at
    }
}
